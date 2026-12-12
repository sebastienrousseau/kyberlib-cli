// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! End-to-end tests that run the compiled `kyberlib-cli` binary.

use std::process::Command;

const OK_LINE: &str =
    "ML-KEM-768 keypair + handshake verified (run `kyberlib-cli tui` for interactive TUI)\n";

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_kyberlib-cli"))
        .args(args)
        .output()
        .expect("spawn kyberlib-cli")
}

#[test]
fn default_mode_prints_one_line_and_exits_zero() {
    let out = run(&[]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), OK_LINE);
    assert!(out.stderr.is_empty());
}

#[test]
fn arguments_other_than_tui_are_ignored() {
    let out = run(&["keygen", "--help"]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), OK_LINE);
}

/// Without a controlling terminal, `tui` mode cannot draw: it reports the
/// error on standard error and exits with status 1. When the test itself
/// runs under a terminal, the child would open the real TUI and wait for
/// keys, so the test returns early there; CI runners have no terminal.
#[test]
fn tui_mode_without_a_terminal_fails_cleanly() {
    if std::fs::File::open("/dev/tty").is_ok() {
        eprintln!("skipped: a controlling terminal is available");
        return;
    }
    let out = Command::new(env!("CARGO_BIN_EXE_kyberlib-cli"))
        .arg("tui")
        .stdin(std::process::Stdio::null())
        .output()
        .expect("spawn kyberlib-cli");
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("TUI error: "));
}
