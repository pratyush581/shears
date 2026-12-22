//! shears — fast git worktree manager for the agent era.

use clap::{Parser, Subcommand};
use rayon::prelude::*;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "shears",
    version,
    about = "Fast git worktree manager for the agent era"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// List worktrees of the current repo, with dirty + ahead/behind flags
    List {
        /// Machine-readable JSON output
        #[arg(long)]
        json: bool,
    },
    /// Add a worktree for <branch>, creating the branch if needed
    Add {
        /// Branch to check out (created from HEAD or --base when missing)
        branch: String,
        /// Start point for a new branch (default: HEAD)
        #[arg(long)]
        base: Option<String>,
        /// Where to put the worktree (default: ../<repo>-<branch>)
        #[arg(long)]
        path: Option<String>,
    },
    /// Remove a worktree by path, directory name, or branch
    Remove {
        /// Worktree path, directory name, or branch
        target: String,
        /// Remove even when dirty
        #[arg(long, short)]
        force: bool,
        /// Also delete the branch (force delete)
        #[arg(long, short)]
        branch: bool,
    },
    /// Prune worktree entries whose directories are gone
    Prune {
        /// Show what would be removed, without removing
        #[arg(long, short)]
        dry_run: bool,
    },
    /// Print a worktree's path (for `eval $(shears switch <target>)`)
    Switch {
        /// Worktree path, directory name, or branch
        target: String,
    },
}

#[derive(serde::Serialize)]
struct Enriched<'a> {
    #[serde(flatten)]
    wt: &'a shears::Worktree,
    dirty: bool,
    ahead: Option<u64>,
    behind: Option<u64>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.cmd) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("shears: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cmd: Cmd) -> Result<(), String> {
    match cmd {
        Cmd::List { json } => {
            let rows = shears::list()?;
            if json {
                let enriched: Vec<Enriched<'_>> = rows
                    .par_iter()
                    .map(|w| {
                        let (ahead, behind) = shears::ahead_behind(&w.path);
                        Enriched {
                            wt: w,
                            dirty: shears::is_dirty(&w.path),
                            ahead,
                            behind,
                        }
                    })
                    .collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&enriched).map_err(|e| e.to_string())?
                );
            } else {
                print_table(&rows);
            }
            Ok(())
        }
        Cmd::Add { branch, base, path } => {
            let p = shears::add(&branch, base.as_deref(), path.as_deref())?;
            println!("{p}");
            Ok(())
        }
        Cmd::Remove {
            target,
            force,
            branch,
        } => {
            let p = shears::remove(&target, force, branch)?;
            println!("removed {p}");
            Ok(())
        }
        Cmd::Prune { dry_run } => {
            let lines = shears::prune(dry_run)?;
            if lines.is_empty() {
                println!("nothing to prune");
            } else {
                for l in &lines {
                    println!("{l}");
                }
            }
            Ok(())
        }
        Cmd::Switch { target } => {
            let p = shears::resolve(&target)?;
            println!("{p}");
            Ok(())
        }
    }
}

fn print_table(rows: &[shears::Worktree]) {
    if rows.is_empty() {
        println!("no worktrees");
        return;
    }
    let headers = ["PATH", "BRANCH", "HEAD", "DIRTY", "AHEAD/BEHIND", "FLAGS"];
    let cells: Vec<[String; 6]> = rows
        .par_iter()
        .map(|w| {
            let branch = w.branch.clone().unwrap_or_else(|| {
                if w.detached {
                    "(detached)".to_string()
                } else {
                    "-".to_string()
                }
            });
            let head: String = w.head.chars().take(7).collect();
            let dirty = if shears::is_dirty(&w.path) { "*" } else { "" };
            let (ahead, behind) = shears::ahead_behind(&w.path);
            let ab = match (ahead, behind) {
                (Some(a), Some(b)) => format!("+{a} -{b}"),
                _ => "-".to_string(),
            };
            let mut flags = Vec::new();
            if w.pruned {
                flags.push("pruned".to_string());
            }
            if w.bare {
                flags.push("bare".to_string());
            }
            if let Some(l) = &w.locked {
                flags.push(format!("locked:{l}"));
            }
            [
                w.path.clone(),
                branch,
                head,
                dirty.to_string(),
                ab,
                flags.join(","),
            ]
        })
        .collect();
    let mut widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
    for row in &cells {
        for (i, c) in row.iter().enumerate() {
            widths[i] = widths[i].max(c.len());
        }
    }
    let mut out = String::new();
    let line = |cells: &[String], widths: &[usize]| -> String {
        let mut s = String::new();
        for (i, c) in cells.iter().enumerate() {
            if i > 0 {
                s.push_str("  ");
            }
            s.push_str(&format!("{c:<width$}", width = widths[i]));
        }
        s.push('\n');
        s
    };
    let header_cells: Vec<String> = headers.iter().map(|h| h.to_string()).collect();
    out.push_str(&line(&header_cells, &widths));
    for row in &cells {
        let row_cells: Vec<String> = row.to_vec();
        out.push_str(&line(&row_cells, &widths));
    }
    print!("{out}");
}
