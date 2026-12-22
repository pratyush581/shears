//! End-to-end tests against throwaway git repos.

use std::path::Path;
use std::process::Command;

fn shears_bin() -> std::path::PathBuf {
    // CARGO_BIN_EXE_ is the canonical handle, but cargo 1.100's per-target
    // out dirs don't always inject it; fall back to the manifest-relative
    // build output (debug for `cargo test`, release for `cargo bench`).
    if let Some(p) = option_env!("CARGO_BIN_EXE_SHEARS") {
        return p.into();
    }
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // Match the profile this unit was compiled with: `cargo test` → debug,
    // `cargo bench` → release.
    let profiles: [&str; 2] = if cfg!(debug_assertions) {
        ["debug", "release"]
    } else {
        ["release", "debug"]
    };
    for profile in profiles {
        let cand = manifest.join("target").join(profile).join("shears");
        if cand.exists() {
            return cand;
        }
    }
    manifest.join("target").join("debug").join("shears")
}

fn shears() -> Command {
    Command::new(shears_bin())
}

/// git init a repo with one commit on main and a `feature-one` branch.
fn fixture(dir: &Path) {
    let git = |args: &[&str]| {
        let st = Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .expect("git exists");
        assert!(
            st.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&st.stderr)
        );
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.name", "test"]);
    git(&["config", "user.email", "t@t"]);
    std::fs::write(dir.join("README.md"), "# fixture\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "init"]);
    git(&["branch", "feature-one"]);
}

fn run(dir: &Path, args: &[&str]) -> (String, String, bool) {
    let out = shears()
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run shears");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.success(),
    )
}

#[test]
fn list_shows_main_worktree() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let (stdout, stderr, ok) = run(dir.path(), &["list"]);
    assert!(ok, "{stderr}");
    assert!(stdout.contains("main"), "{stdout}");
}

#[test]
fn add_switch_list_remove_cycle() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let (stdout, stderr, ok) = run(dir.path(), &["add", "feature-one"]);
    assert!(ok, "{stderr}");
    let wt = stdout.trim().to_string();
    assert!(Path::new(&wt).exists(), "worktree dir missing: {wt}");

    let (sw, stderr, ok) = run(dir.path(), &["switch", "feature-one"]);
    assert!(ok, "{stderr}");
    assert_eq!(sw.trim(), wt, "switch must print the worktree path");

    let (ls, stderr, ok) = run(dir.path(), &["list"]);
    assert!(ok, "{stderr}");
    assert!(ls.contains("feature-one"), "{ls}");

    let (_rm, stderr, ok) = run(dir.path(), &["remove", "feature-one", "--branch"]);
    assert!(ok, "{stderr}");
    assert!(!Path::new(&wt).exists(), "worktree dir still there");

    let (ls, _, _) = run(dir.path(), &["list"]);
    assert!(!ls.contains("feature-one"), "{ls}");
}

#[test]
fn add_creates_missing_branch() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let (stdout, stderr, ok) = run(dir.path(), &["add", "brand-new", "--base", "feature-one"]);
    assert!(ok, "{stderr}");
    let wt = stdout.trim().to_string();
    let st = Command::new("git")
        .args(["-C", &wt, "rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .unwrap();
    assert!(st.status.success());
    assert_eq!(String::from_utf8_lossy(&st.stdout).trim(), "brand-new");
}

#[test]
fn json_lists_dirty_flag() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let (stdout, stderr, ok) = run(dir.path(), &["add", "feature-one"]);
    assert!(ok, "{stderr}");
    let wt = stdout.trim().to_string();
    std::fs::write(Path::new(&wt).join("junk.txt"), "x").unwrap();
    let (ls, stderr, ok) = run(dir.path(), &["list", "--json"]);
    assert!(ok, "{stderr}");
    let parsed: serde_json::Value = serde_json::from_str(&ls).expect("valid json");
    let arr = parsed.as_array().expect("array");
    let entry = arr
        .iter()
        .find(|e| e["branch"] == serde_json::json!("feature-one"))
        .expect("feature-one entry");
    assert_eq!(entry["dirty"], serde_json::json!(true));
}

#[test]
fn prune_cleans_stale_entries() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let (stdout, stderr, ok) = run(dir.path(), &["add", "feature-one"]);
    assert!(ok, "{stderr}");
    let wt = stdout.trim().to_string();
    std::fs::remove_dir_all(&wt).unwrap();
    let (_dry, stderr, ok) = run(dir.path(), &["prune", "--dry-run"]);
    assert!(ok, "dry-run unsupported?: {stderr}");
    let (ls, _, _) = run(dir.path(), &["list"]);
    assert!(ls.contains("feature-one"), "dry-run must not remove: {ls}");
    let (pr, stderr, ok) = run(dir.path(), &["prune"]);
    assert!(ok, "{stderr}");
    assert!(pr.to_lowercase().contains("remov"), "prune output: {pr}");
    let (ls, _, _) = run(dir.path(), &["list"]);
    assert!(!ls.contains("feature-one"), "{ls}");
}
