//! Integration tests. CARGO_BIN_EXE_TOOL resolves to the built binary —
//! rename the package and this env var follows automatically.

use std::process::Command;

#[test]
fn cli_help_works() {
    let out = Command::new(env!("CARGO_BIN_EXE_TOOL"))
        .arg("--help")
        .output()
        .expect("failed to run the binary");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("--help") || stdout.contains("Usage"), "got: {stdout}");
}