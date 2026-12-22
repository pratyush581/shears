//! shears core — parse and drive `git worktree` without the incantations.
//!
//! Everything shells out to `git`, so git stays the source of truth:
//! no database, no state files, works with any git >= 2.5.

use std::process::Command;

/// One row of `git worktree list --porcelain`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Worktree {
    pub path: String,
    pub head: String,
    pub branch: Option<String>,
    pub bare: bool,
    pub detached: bool,
    pub pruned: bool,
    pub locked: Option<String>,
}

#[derive(Default)]
struct RowBuilder {
    path: String,
    head: String,
    branch: Option<String>,
    bare: bool,
    detached: bool,
    pruned: bool,
    locked: Option<String>,
}

impl RowBuilder {
    fn finish(self) -> Worktree {
        Worktree {
            path: self.path,
            head: self.head,
            branch: self.branch,
            bare: self.bare,
            detached: self.detached,
            pruned: self.pruned,
            locked: self.locked,
        }
    }
}

/// Run git; return trimmed stdout, or stderr as the error.
pub fn git(args: &[&str], cwd: Option<&str>) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.args(args);
    if let Some(cwd) = cwd {
        cmd.current_dir(cwd);
    }
    let out = cmd.output().map_err(|e| format!("git {args:?}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Parse `git worktree list --porcelain` output into rows.
pub fn parse_porcelain(out: &str) -> Vec<Worktree> {
    let mut rows = Vec::new();
    let mut cur = RowBuilder::default();
    let mut started = false;
    for line in out.lines() {
        if line.is_empty() {
            if started {
                rows.push(cur.finish());
            }
            cur = RowBuilder::default();
            started = false;
            continue;
        }
        started = true;
        let (key, val) = match line.split_once(' ') {
            Some((k, v)) => (k, v),
            None => (line, ""),
        };
        match key {
            "worktree" => cur.path = val.to_string(),
            "HEAD" => cur.head = val.to_string(),
            "branch" => {
                cur.branch = Some(val.strip_prefix("refs/heads/").unwrap_or(val).to_string())
            }
            "detached" => cur.detached = true,
            "bare" => cur.bare = true,
            "pruned" => cur.pruned = true,
            "locked" => {
                cur.locked = Some(if val.is_empty() {
                    "yes".to_string()
                } else {
                    val.to_string()
                })
            }
            _ => {}
        }
    }
    if started {
        rows.push(cur.finish());
    }
    rows
}

/// True when the worktree has uncommitted changes.
pub fn is_dirty(path: &str) -> bool {
    git(&["-C", path, "status", "--porcelain"], None)
        .map(|s| !s.is_empty())
        .unwrap_or(false)
}

/// (ahead, behind) vs the branch upstream, when there is one.
pub fn ahead_behind(path: &str) -> (Option<u64>, Option<u64>) {
    let out = match git(
        &[
            "-C",
            path,
            "rev-list",
            "--left-right",
            "--count",
            "@{upstream}...HEAD",
        ],
        None,
    ) {
        Ok(s) => s,
        Err(_) => return (None, None),
    };
    let mut parts = out.split_whitespace();
    let behind = parts.next().and_then(|v| v.parse().ok());
    let ahead = parts.next().and_then(|v| v.parse().ok());
    (ahead, behind)
}

/// Top level of the current repo.
pub fn repo_root() -> Result<String, String> {
    git(&["rev-parse", "--show-toplevel"], None)
}

/// All worktrees of the current repo.
pub fn list() -> Result<Vec<Worktree>, String> {
    let out = git(&["worktree", "list", "--porcelain"], None)?;
    Ok(parse_porcelain(&out))
}

/// Resolve a target (path | worktree dir name | branch) to an absolute worktree path.
pub fn resolve(target: &str) -> Result<String, String> {
    let rows = list()?;
    let as_path = std::path::Path::new(target);
    if as_path.exists() {
        let abs = std::fs::canonicalize(as_path).map_err(|e| format!("{target}: {e}"))?;
        for w in &rows {
            if let Ok(wp) = std::fs::canonicalize(&w.path)
                && wp == abs
            {
                return Ok(w.path.clone());
            }
        }
    }
    for w in &rows {
        let name = std::path::Path::new(&w.path)
            .file_name()
            .and_then(|s| s.to_str());
        if name == Some(target) {
            return Ok(w.path.clone());
        }
    }
    for w in &rows {
        if w.branch.as_deref() == Some(target) {
            return Ok(w.path.clone());
        }
    }
    Err(format!(
        "no worktree matches {target:?} — try `shears list`"
    ))
}

/// Add a worktree for `branch`, creating the branch from `base` when missing.
/// Returns the absolute worktree path.
pub fn add(branch: &str, base: Option<&str>, path: Option<&str>) -> Result<String, String> {
    let root = repo_root()?;
    let dest = match path {
        Some(p) => p.to_string(),
        None => {
            let repo_name = std::path::Path::new(&root)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("repo");
            let safe = branch.replace('/', "-");
            format!("../{repo_name}-{safe}")
        }
    };
    let branch_ref = format!("refs/heads/{branch}");
    let exists = git(&["show-ref", "--verify", "--quiet", &branch_ref], None).is_ok();
    let mut args: Vec<&str> = vec!["worktree", "add"];
    if exists {
        args.push(&dest);
        args.push(branch);
    } else {
        args.push("-b");
        args.push(branch);
        args.push(&dest);
        if let Some(b) = base {
            args.push(b);
        }
    }
    git(&args, None)?;
    std::fs::canonicalize(&dest)
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|e| format!("{dest}: {e}"))
}

/// Remove a worktree (by path | dir name | branch); optionally delete its branch.
/// Returns the removed path.
pub fn remove(target: &str, force: bool, delete_branch: bool) -> Result<String, String> {
    let path = resolve(target)?;
    let branch = list()?
        .into_iter()
        .find(|w| w.path == path)
        .and_then(|w| w.branch);
    let mut args: Vec<&str> = vec!["worktree", "remove"];
    if force {
        args.push("--force");
    }
    args.push(&path);
    git(&args, None)?;
    if delete_branch && let Some(b) = branch {
        git(&["branch", "-D", &b], None)?;
    }
    Ok(path)
}

/// Prune worktree admin entries whose directories are gone.
/// Returns the prune report lines (empty when nothing to do).
pub fn prune(dry_run: bool) -> Result<Vec<String>, String> {
    let mut args: Vec<&str> = vec!["worktree", "prune", "--verbose"];
    if dry_run {
        args.push("--dry-run");
    }
    let out = Command::new("git")
        .args(&args)
        .output()
        .map_err(|e| format!("git {args:?}: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    // git writes the prune report ("Removing worktrees/…") to stderr.
    let report = String::from_utf8_lossy(&out.stderr);
    Ok(report.lines().map(str::to_string).collect())
}
