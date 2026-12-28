// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI integration tests for sigmaos-choom.

use std::process::Command;

fn choom(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_sigmaos-choom"))
        .args(args)
        .output()
        .unwrap()
}

fn self_pid() -> String {
    std::process::id().to_string()
}

#[test]
fn version_string() {
    let o = choom(&["-V"]);
    assert!(o.status.success());
    assert_eq!(
        String::from_utf8_lossy(&o.stdout).trim(),
        "choom from util-linux 2.41.3"
    );
}

#[test]
fn show_self() {
    let pid = self_pid();
    let o = choom(&["-p", &pid]);
    assert!(o.status.success());
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains(&format!("pid {pid}'s current OOM score:")));
    assert!(out.contains(&format!("pid {pid}'s current OOM score adjust value:")));
}

#[test]
fn set_and_restore() {
    let pid = self_pid();
    let o = choom(&["-n", "42", "-p", &pid]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("OOM score adjust value changed"), "got: {out}");
    let o2 = choom(&["-n", "0", "-p", &pid]);
    assert!(o2.status.success());
}

#[test]
fn no_pid_or_command() {
    let o = choom(&[]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("no PID or COMMAND specified"));
    assert!(err.contains("Try 'choom --help'"));
}

#[test]
fn no_adjust_with_command() {
    let o = choom(&["/bin/true"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("no OOM score adjust value specified"));
}

#[test]
fn pid_and_command_invalid() {
    let pid = self_pid();
    let o = choom(&["-p", &pid, "/bin/true"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("invalid argument: /bin/true"));
}

#[test]
fn bad_pid() {
    let o = choom(&["-p", "notapid"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("invalid PID argument: 'notapid'"));
}

#[test]
fn bad_adjust() {
    let o = choom(&["-n", "abc", "-p", "1"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("invalid adjust argument: 'abc'"));
}

#[test]
fn pid_zero_is_falsy() {
    let o = choom(&["-p", "0"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("no PID or COMMAND specified"));
}

#[test]
fn exec_mode_success() {
    let o = choom(&["-n", "7", "/bin/true"]);
    assert!(o.status.success());
}

#[test]
fn exec_missing_127() {
    let o = choom(&["-n", "7", "sigmaos-no-such-cmd-xyz"]);
    assert_eq!(o.status.code(), Some(127));
    assert!(String::from_utf8_lossy(&o.stderr).contains("failed to execute"));
}

#[test]
fn exec_eacces_126() {
    let o = choom(&["-n", "7", "/etc/hostname"]);
    assert_eq!(o.status.code(), Some(126));
}

#[test]
fn getopt_error_try_help() {
    let o = choom(&["--bogus"]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("unrecognized option '--bogus'"));
    assert!(err.contains("Try 'choom --help'"));
}
