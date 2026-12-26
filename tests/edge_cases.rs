use std::process::Command;

fn run(args: &[&str]) -> (String, i32) {
    let output = Command::new(env!("CARGO_BIN_EXE_rlpenc"))
        .args(args)
        .output()
        .expect("rlpenc should start");
    let stdout = String::from_utf8(output.stdout).expect("stdout is utf8");
    (stdout.trim().to_string(), output.status.code().unwrap_or(-1))
}

#[test]
fn empty_string_and_empty_list() {
    assert_eq!(run(&["0x"]), ("0x80".to_string(), 0));
    assert_eq!(run(&["()"]), ("0xc0".to_string(), 0));
}

#[test]
fn whitespace_around_tokens_is_ignored() {
    assert_eq!(run(&["0x01, 0x02"]), ("0xc20102".to_string(), 0));
}

#[test]
fn long_payload_gets_length_prefix() {
    let long = format!("0x{}", "ab".repeat(56));
    let (stdout, code) = run(&[&long]);
    assert_eq!(code, 0);
    assert!(stdout.starts_with("0xb838"), "got {stdout}");
}
