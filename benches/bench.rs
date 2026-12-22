//! Benchmarks — the speed story vs `git worktree` + bash loops lives here.

use criterion::{Criterion, black_box, criterion_group, criterion_main};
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

fn big_porcelain(n: usize) -> String {
    let mut s = String::new();
    for i in 0..n {
        let sha = format!("{i:040x}");
        s.push_str(&format!(
            "worktree /repo/wt-{i}\nHEAD {sha}\nbranch refs/heads/branch-{i}\n\n"
        ));
    }
    s
}

fn bench_parse(c: &mut Criterion) {
    let data = big_porcelain(10_000);
    c.bench_function("parse_porcelain_10k", |b| {
        b.iter(|| shears::parse_porcelain(black_box(&data)))
    });
}

/// Build a repo with `n` worktrees (the agent-era "hundreds of branches" case).
/// Worktrees live inside the tempdir so repeated runs never collide.
fn worktree_repo(n: usize) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(&root)
            .output()
            .expect("git");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.name", "bench"]);
    git(&["config", "user.email", "b@b"]);
    std::fs::write(root.join("f"), "x").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "init"]);
    for i in 0..n {
        git(&["branch", &format!("b{i}")]);
        let wt = dir.path().join(format!("wt-{i}"));
        git(&[
            "worktree",
            "add",
            "-q",
            wt.to_str().expect("utf8"),
            &format!("b{i}"),
        ]);
    }
    let out = Command::new("git")
        .args(["worktree", "list"])
        .current_dir(&root)
        .output()
        .expect("git");
    let listed = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        listed.lines().count(),
        n + 1,
        "fixture must have n worktrees"
    );
    dir
}

/// The bash-script way incumbents do it: one process pair per worktree.
const BASH_LOOP: &str = r#"
for d in $(git worktree list --porcelain | awk '/^worktree /{print $2}'); do
  git -C "$d" status --porcelain >/dev/null
  git -C "$d" rev-list --left-right --count '@{upstream}...HEAD' >/dev/null 2>&1
done
"#;

fn bench_list_200(c: &mut Criterion) {
    let dir = worktree_repo(200);
    let p = dir.path().join("repo");
    let mut g = c.benchmark_group("list_200_worktrees");
    // Each iteration shells out ~400 times; 10 samples keep `cargo bench`
    // under two minutes while staying statistically solid.
    g.sample_size(10);
    g.bench_function("shears_enriched", |b| {
        b.iter(|| {
            let out = Command::new(shears_bin())
                .arg("list")
                .current_dir(&p)
                .output()
                .unwrap();
            black_box(out.stdout)
        })
    });
    g.bench_function("bash_script_way", |b| {
        b.iter(|| {
            let out = Command::new("bash")
                .arg("-c")
                .arg(BASH_LOOP)
                .current_dir(&p)
                .output()
                .unwrap();
            black_box(out.stdout)
        })
    });
    g.bench_function("git_porcelain_bare", |b| {
        b.iter(|| {
            let out = Command::new("git")
                .args(["worktree", "list", "--porcelain"])
                .current_dir(&p)
                .output()
                .unwrap();
            black_box(out.stdout)
        })
    });
    g.finish();
}

criterion_group!(benches, bench_parse, bench_list_200);
criterion_main!(benches);
