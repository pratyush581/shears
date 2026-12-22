<!--
  RUST TOOL TEMPLATE — pratyush581/rust-tool-template

  The daily Rust tool series: one tool/day, mac + linux + windows binaries,
  MIT/Apache dual license, criterion benches, benchmark vs the incumbent.

  Daily flow:
    gh repo create mytool --template rust-tool-template --public
    Then replace every TOOL / USER / INCUMBENT marker, fill the README,
    and ship: push a v* tag → CI builds 5 platforms + publishes.
-->

# TOOL

> One-line pitch: what it does and which incumbent it replaces.

[![ci](https://github.com/USER/TOOL/actions/workflows/ci.yml/badge.svg)](https://github.com/USER/TOOL/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/TOOL.svg)](https://crates.io/crates/TOOL)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

**TOOL** is a Rust rebuild of INCUMBENT — faster, one static binary,
macOS + Linux + Windows (arm64 and x86_64).

<!-- 2–4 sentences: the problem, why INCUMBENT falls short (slow / old /
     unmaintained / paid / platform-locked), what TOOL does better. -->

## Benchmark

Measured on \<machine + chip\>, \<date\>. Reproduce with `cargo bench`.

| Workload | TOOL | INCUMBENT | Speedup |
|----------|------|-----------|---------|
|          |      |           |         |

## Install

**From crates.io**

```sh
cargo install TOOL
```

**Prebuilt binary** (no Rust needed) — grab from
[releases](https://github.com/USER/TOOL/releases/latest):

| Platform | Asset |
|----------|-------|
| macOS (Apple silicon) | `TOOL-aarch64-apple-darwin.tar.gz` |
| macOS (Intel) | `TOOL-x86_64-apple-darwin.tar.gz` |
| Linux (x86_64) | `TOOL-x86_64-unknown-linux-gnu.tar.gz` |
| Linux (arm64) | `TOOL-aarch64-unknown-linux-gnu.tar.gz` |
| Windows (x86_64) | `TOOL-x86_64-pc-windows-msvc.zip` |

```sh
# macOS / Linux
tar xzf TOOL-*<your-arch>*.tar.gz
sudo install TOOL-*<your-arch>* /usr/local/bin/

# Windows: extract the .zip, put TOOL.exe on PATH
```

## Quickstart

```sh
TOOL --help          # every flag, self-documenting
TOOL <real example>  # copy-pasteable, real output
```

## Uninstall

```sh
cargo uninstall TOOL        # or: rm the binary / brew uninstall
```

## Usage

<!-- One subsection per feature: real command, real output snippet. -->

## Why Rust?

<!-- Speed, memory safety, single binary, cross-platform. Link the bench. -->

## License

MIT OR Apache-2.0 — both texts in-repo; pick per your liking.

## Contributing

`cargo test && cargo clippy --all-targets -- -D warnings` before PRs.
Issues and ideas welcome.