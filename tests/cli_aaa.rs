// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::fs;
use std::process::Command;

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_debclean")
}

#[test]
fn help_prints_usage_and_exits_zero_aaa() {
    // Arrange
    let mut cmd = Command::new(bin_path());
    cmd.arg("--help");

    // Act
    let out = cmd.output().expect("spawn debclean");

    // Assert
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage: debclean"));
}

#[test]
fn unknown_option_exits_two_aaa() {
    // Arrange
    let mut cmd = Command::new(bin_path());
    cmd.arg("--bogus-flag");

    // Act
    let out = cmd.output().expect("spawn debclean");

    // Assert
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn dry_run_json_outputs_valid_summary_without_deleting_aaa() {
    // Arrange
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("debian")).unwrap();
    fs::write(d.path().join("debian/files"), b"pkg_1_amd64.deb\n").unwrap();
    let mut cmd = Command::new(bin_path());
    cmd.args(["--dry-run", "--json", d.path().to_str().unwrap()]);

    // Act
    let out = cmd.output().expect("spawn debclean");

    // Assert
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"dry_run\":true"));
    assert!(stdout.contains("\"count\":1"));
    assert!(d.path().join("debian/files").exists());
}

#[test]
fn xclean_yes_refuses_applied_quilt_patches_without_force_aaa() {
    // Arrange
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join(".pc")).unwrap();
    fs::write(d.path().join(".pc/applied-patches"), b"01-demo.patch\n").unwrap();
    let mut cmd = Command::new(bin_path());
    cmd.args(["--xclean", "--yes", d.path().to_str().unwrap()]);

    // Act
    let out = cmd.output().expect("spawn debclean");

    // Assert
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("01-demo.patch"));
    assert!(d.path().join(".pc").exists());
}
