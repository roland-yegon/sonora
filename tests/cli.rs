//! End-to-end checks for the command-line bootstrap.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sonora"))
        .args(args)
        .output()
        .expect("failed to execute the sonora binary")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout should be valid UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr should be valid UTF-8")
}

#[test]
fn version_flag_prints_the_package_version() {
    let output = run(&["--version"]);

    assert!(output.status.success());
    assert_eq!(
        stdout(&output).trim(),
        format!("sonora {}", env!("CARGO_PKG_VERSION"))
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn help_flag_lists_supported_options() {
    let output = run(&["--help"]);

    assert!(output.status.success());
    let output = stdout(&output);
    assert!(output.contains("Usage: sonora"));
    assert!(output.contains("--help"));
    assert!(output.contains("--version"));
}

#[test]
fn unknown_option_fails_with_usage_error_code() {
    let output = run(&["--definitely-not-an-option"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("unrecognized option"));
}

#[test]
fn unexpected_positional_argument_fails_with_usage_error_code() {
    let output = run(&["track.flac"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("unexpected argument"));
}

#[test]
fn interactive_mode_requires_a_terminal() {
    let output = run(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("must be a terminal"));
}
