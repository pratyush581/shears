//! TOOL — one-line pitch.
//!
//! Replace this stub with the real CLI. `clap` derive and `criterion`
//! benches are pre-wired in Cargo.toml; CI builds macOS/Linux/Windows
//! binaries and publishes to crates.io on every `v*` tag.

use clap::Parser;

/// TOOL — one-line pitch.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    /// TODO: replace with real flags/subcommands.
    #[arg(long, help = "Example flag (remove me)")]
    example: Option<String>,
}

fn main() {
    let cli = Cli::parse();
    // TODO: real behavior.
    println!("TOOL: {cli:?}");
}