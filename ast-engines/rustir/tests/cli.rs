use std::process::Command;
fn rustir(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_rustir")).args(args).output().unwrap()
}
#[test]
fn help_succeeds() {
    let output = rustir(&["help"]);
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout).unwrap().starts_with("Usage:"));
}
#[test]
fn parse_project_succeeds() {
    let dir = std::env::temp_dir().join(format!("rustir-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
            dir.join("lib.rs"),
            "pub struct Alpha;\npub fn beta() -> Alpha { Alpha }\n",
        )
        .unwrap();
    let output = rustir(&["parse", dir.to_str().unwrap()]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(output.status.success());
}
#[test]
fn unknown_command_fails_with_usage_code() {
    let output = rustir(&["bogus"]);
    assert_eq!(output.status.code(), Some(2));
}
