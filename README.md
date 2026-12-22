# shears

> Fast git worktree manager for the agent era — list, add, switch, prune, remove worktrees as one binary.

[![ci](https://github.com/pratyush581/shears/actions/workflows/ci.yml/badge.svg)](https://github.com/pratyush581/shears/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/shears.svg)](https://crates.io/crates/shears)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

**shears** is a Rust rebuild of the `git worktree` + bash-script zoo (gwm, wtp, tree-me,
worktrunk) — one static binary, no runtime beyond git itself, JSON output for agents, and a
table that tells you what's dirty and what's ahead/behind *before* you `cd` into it.

Git worktrees exploded as a workflow with AI coding agents: one repo, many parallel branches,
each agent or bugfix in its own checkout. But `git worktree add ../feature-x feature-x` is
verbose, pruning stale entries is manual, and every 2025 blog post about worktrees is somebody
writing their own script. shears collapses the whole loop into five commands that work the
same on macOS, Linux, and Windows:

```sh
shears add feature-x             # create branch (if needed) + worktree, print its path
eval $(shears switch feature-x)  # jump into it from your shell
shears list                      # every worktree: branch, HEAD, dirty, ahead/behind
shears remove feature-x -b       # remove worktree + delete branch
shears prune                     # clean up entries whose directories are gone
```

## Benchmark

Measured on MacBook Pro M1 Max (10 cores), macOS, git 2.54, 2026-12-22.
Reproduce: `cargo bench` (criterion, release build). The "bash-script way" =
what gwm/wtp-style scripts do: one serial `git` call per worktree.

| Workload | shears | bash-script way | `git worktree list` (bare) |
|----------|--------|-----------------|------------------------------|
| list 200 worktrees, dirty + ahead/behind | **1.36 s** | 5.56 s — **shears 4.1× faster** | 43.8 ms (unenriched) |
| parse 10k porcelain rows | **0.98 ms** (~10 µs/line) | — | — |

<!-- Honest framing: shears adds per-worktree status + upstream deltas that bare git doesn't
     give you; the bash-script incumbents pay a process-spawn cost per worktree, which
     shears amortizes by running the same calls rayon-parallel from one binary. -->

## Install

**From crates.io**

```sh
cargo install shears
```

**Prebuilt binary** (no Rust needed) — grab from
[releases](https://github.com/pratyush581/shears/releases/latest):

| Platform | Asset |
|----------|-------|
| macOS (Apple silicon) | `shears-aarch64-apple-darwin.tar.gz` |
| macOS (Intel) | `shears-x86_64-apple-darwin.tar.gz` |
| Linux (x86_64) | `shears-x86_64-unknown-linux-gnu.tar.gz` |
| Linux (arm64) | `shears-aarch64-unknown-linux-gnu.tar.gz` |
| Windows (x86_64) | `shears-x86_64-pc-windows-msvc.zip` |

```sh
# macOS / Linux
tar xzf shears-*<your-arch>*.tar.gz
sudo install shears-*<your-arch>* /usr/local/bin/

# Windows: extract the .zip, put shears.exe on PATH
```

Requires: git ≥ 2.5 (it's a git tool). That's it — no runtime, no venv, no Node.

## Quickstart

```sh
cd your-repo
shears add feature-x             # prints: /path/to/your-repo-feature-x
eval $(shears switch feature-x)  # cd into it (zsh/fish: works as-is)
shears list --json               # machine-readable, for agents and scripts
```

## Usage

### `shears list [--json]`

Every worktree with branch, short HEAD, dirty flag, ahead/behind vs upstream, and flags
(pruned/locked/bare/detached):

```
$ shears list
PATH                          BRANCH      HEAD     DIRTY  AHEAD/BEHIND  FLAGS
...
```

`--json` emits the same data as a JSON array — `path`, `head`, `branch`, `bare`, `detached`,
`pruned`, `locked`, `dirty`, `ahead`, `behind`.

### `shears add <branch> [--base <ref>] [--path <dir>]`

Checks out `branch` into a sibling directory `../<repo>-<branch>`, creating the branch from
`HEAD` (or `--base`) when it doesn't exist yet. Prints the absolute path — script-friendly:

```sh
wt=$(shears add hotfix/login)   # nested branch names become hotfix-login
```

### `shears remove <target> [-f] [-b]`

`<target>` = path, directory name, or branch. `-f` removes a dirty worktree; `-b` also
deletes the branch (force delete, like `git branch -D`).

### `shears prune [-n]`

Removes worktree admin entries whose directories vanished (rm -rf'd checkouts, crashed agent
sessions…). `-n` shows what would go without removing.

### `shears switch <target>`

Prints the worktree path — pair it with your shell:

```sh
# ~/.zshrc or ~/.bashrc
sw() { cd "$(shears switch "$@")"; }
```

## Why Rust?

- **One binary, three platforms** — the incumbents are bash scripts, Go tools, or platform-locked;
  shears ships mac (arm64+x64), Linux (x64+arm64), Windows (x64) from one CI.
- **No runtime tax** — vs the Python/Node embedded tooling and venv rituals, startup is instant
  and there's nothing to install.
- **git is the database** — shears stores no state; everything it knows comes from porcelain
  output, so it never desyncs from your repo.
- **Agent-ready** — `--json` output, path-printing commands, exit codes as gates.

## License

MIT OR Apache-2.0 — both texts in-repo; pick per your liking.

## Contributing

`cargo test && cargo clippy --all-targets -- -D warnings` before PRs.
Issues and ideas welcome.