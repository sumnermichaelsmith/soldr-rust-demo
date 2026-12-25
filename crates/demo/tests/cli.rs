//! Integration tests for the `demo` binary.
//!
//! Declared to CI as `demo:test:cli`; keep integration tests in files like this
//! rather than in the lib unit harness. `CARGO_BIN_EXE_demo` resolves to the
//! binary cargo just built, so the test exercises the real executable.

use std::process::Command;

fn run(args: &[&str]) -> String {
    let output = match Command::new(env!("CARGO_BIN_EXE_demo")).args(args).output() {
        Ok(output) => output,
        Err(err) => panic!("demo binary should be executable: {err}"),
    };
    assert!(
        output.status.success(),
        "demo failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[test]
fn greets_the_world_without_arguments() {
    assert_eq!(run(&[]), "Hello, world!");
}

#[test]
fn greets_each_name() {
    assert_eq!(
        run(&["ada", "grace"]),
        "Hello, ada!\nHello, grace!\nBut who is ada?"
    );
}

#[test]
fn splits_comma_separated_names() {
    assert_eq!(
        run(&["ada, grace"]),
        "Hello, ada!\nHello, grace!\nBut who is ada?"
    );
}

#[test]
fn follows_up_with_the_first_name_alone() {
    assert_eq!(run(&["ada"]), "Hello, ada!\nBut who is ada?");
}
