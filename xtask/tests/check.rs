#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn plain_check_reports_a_failed_release_build() {
    // Let the earlier checks pass without starting Cargo recursively. Stop
    // before the build can replace any existing preview in the checkout.
    let dir = tempfile::tempdir().unwrap();
    let cargo = dir.path().join("cargo");
    fs::write(
        &cargo,
        r#"#!/bin/sh
case "$*" in
    "build "*--release*) echo "release build reached" >&2; exit 1 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(cargo, fs::Permissions::from_mode(0o755)).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("check")
        .env("PATH", dir.path())
        .output()
        .unwrap();
    assert!(!result.status.success());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("release build reached"), "{stderr}");
}
