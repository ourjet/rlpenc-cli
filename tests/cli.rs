use std::process::Command;

fn run(args: &[&str]) -> (String, String, i32) {
    let output = Command::new(env!("CARGO_BIN_EXE_rlpenc"))
        .args(args)
        .output()
        .expect("failed to start rlpenc");
    let stdout = String::from_utf8(output.stdout).expect("stdout is utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr is utf8");
    (
        stdout.trim().to_string(),
        stderr.trim().to_string(),
        output.status.code().unwrap_or(-1),
    )
}

#[test]
fn encodes_flat_list() {
    let (stdout, _, code) = run(&["0x01,0x02,0x03"]);
    assert_eq!(code, 0);
    assert_eq!(stdout, "0xc3010203");
}

#[test]
fn encodes_nested_list() {
    let (stdout, _, code) = run(&["(0x636174,0x646f67),0x00"]);
    assert_eq!(code, 0);
    assert_eq!(stdout, "0xcac88363617483646f6700");
}

#[test]
fn single_byte_stays_unprefixed() {
    let (stdout, _, code) = run(&["0x7f"]);
    assert_eq!(code, 0);
    assert_eq!(stdout, "0x7f");
}

#[test]
fn upper_flag_changes_digits() {
    let (stdout, _, code) = run(&["--upper", "0xdeadbeef"]);
    assert_eq!(code, 0);
    assert_eq!(stdout, "0x84DEADBEEF");
}

#[test]
fn bad_hex_exits_one() {
    let (stdout, stderr, code) = run(&["0xzz"]);
    assert_eq!(code, 1);
    assert_eq!(stdout, "");
    assert!(stderr.starts_with("error:"), "stderr was {stderr}");
}

#[test]
fn missing_expression_exits_two() {
    let (stdout, stderr, code) = run(&[]);
    assert_eq!(code, 2);
    assert_eq!(stdout, "");
    assert!(stderr.contains("missing expression"), "stderr was {stderr}");
}

#[test]
fn unknown_flag_exits_two() {
    let (_, stderr, code) = run(&["--nope"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("unknown flag"), "stderr was {stderr}");
}
