use std::process::Command;
use std::env::temp_dir;
use std::fs::{create_dir_all, read_to_string, remove_dir_all, remove_file, write};
use std::process::Output;
fn rustir(args: &[&str]) -> Output {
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
    let dir = temp_dir().join(format!("rustir-cli-{}", std::process::id()));
    create_dir_all(&dir).unwrap();
    write(
            dir.join("lib.rs"),
            "pub struct Alpha;\npub fn beta() -> Alpha { Alpha }\n",
        )
        .unwrap();
    let output = rustir(&["parse", dir.to_str().unwrap()]);
    remove_dir_all(&dir).unwrap();
    assert!(output.status.success());
}
#[test]
fn name_conflicts_abort_parse_and_render_with_a_report() {
    let dir = temp_dir()
        .join(format!("rustir-cli-conflicts-{}", std::process::id()));
    let _ = remove_dir_all(&dir);
    create_dir_all(&dir).unwrap();
    write(dir.join("lib.rs"), "mod a; mod b;").unwrap();
    write(dir.join("a.rs"), "pub struct One; pub enum DType { F32 }").unwrap();
    let adapter = "use crate::a::DType;
        fn convert(dtype: candle_core::DType) -> DType {
            match dtype { candle_core::DType::F32 => DType::F32 }
        }";
    write(dir.join("b.rs"), format!("pub struct One;\n{adapter}")).unwrap();
    let report = dir.join("name-conflicts.yaml");
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rustir"))
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap()
    };
    let parsed = invoke(&["parse", "."]);
    let parse_yaml = read_to_string(&report).unwrap();
    remove_file(&report).unwrap();
    write(dir.join("b.rs"), adapter).unwrap();
    let rendered = invoke(&["render", ".", "--out", "output"]);
    let render_yaml = read_to_string(&report).unwrap();
    assert!(! dir.join("output").exists());
    remove_dir_all(&dir).unwrap();
    assert_eq!(parsed.status.code(), Some(1));
    assert!(parsed.stdout.is_empty());
    assert!(String::from_utf8_lossy(& parsed.stderr).contains("2 name conflict(s)"));
    assert!(parse_yaml.contains("name: \"One\""));
    assert_eq!(rendered.status.code(), Some(1));
    assert!(rendered.stdout.is_empty());
    assert!(String::from_utf8_lossy(& rendered.stderr).contains("1 name conflict(s)"));
    assert!(! render_yaml.contains("name: \"One\""));
    for yaml in [&parse_yaml, &render_yaml] {
        assert!(yaml.contains("name: \"DType\""));
        assert!(yaml.contains("    external_paths:\n      - \"candle_core::DType\"\n"));
    }
}
#[test]
fn unknown_command_fails_with_usage_code() {
    let output = rustir(&["bogus"]);
    assert_eq!(output.status.code(), Some(2));
}
