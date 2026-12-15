use super::*;
fn invoke(args: &[&str]) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run(args.iter().map(|a| a.to_string()), &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}
#[test]
fn help_prints_usage() {
    let (code, out, err) = invoke(&["help"]);
    assert_eq!(code, 0);
    assert_eq!(out, USAGE);
    assert!(err.is_empty());
}
#[test]
fn unknown_command_exits_with_two() {
    let (code, out, err) = invoke(&["bogus"]);
    assert_eq!(code, 2);
    assert!(out.is_empty());
    assert_eq!(err, "error: usage error: unknown command: bogus\n");
}
#[test]
fn missing_project_exits_with_one() {
    let (code, out, err) = invoke(&["parse", "/nonexistent/rustir/project"]);
    assert_eq!(code, 1);
    assert!(out.is_empty());
    assert!(err.starts_with("error: not found: "));
}
#[test]
fn name_conflicts_end_the_run_with_all_conflicts_listed() {
    let dir = scratch("conflicts");
    std::fs::write(dir.join("Cargo.toml"), "[dependencies]\ncandle-core = \"1\"\n")
        .unwrap();
    std::fs::write(dir.join("a.rs"), "pub struct One; pub struct DType;").unwrap();
    std::fs::write(
            dir.join("b.rs"),
            "pub struct One; fn convert(_: candle_core::DType) {}",
        )
        .unwrap();
    let (code, out, err) = invoke(&["parse", dir.to_str().unwrap()]);
    let report = std::env::current_dir().unwrap().join(crate::error::CONFLICTS_FILE);
    let yaml = std::fs::read_to_string(&report).unwrap();
    let _ = std::fs::remove_file(&report);
    assert_eq!(code, 1);
    assert!(out.is_empty());
    assert!(err.contains("2 name conflict(s)"));
    assert!(yaml.contains("name: \"One\""));
    assert!(yaml.contains("name: \"DType\""));
    assert!(yaml.contains("    external_paths:\n      - \"candle_core::DType\"\n"));
    std::fs::write(dir.join("b.rs"), "fn convert(_: candle_core::DType) {}").unwrap();
    let output = dir.join("output");
    let (code, out, err) = invoke(
        &["render", dir.to_str().unwrap(), "--out", output.to_str().unwrap()],
    );
    let yaml = std::fs::read_to_string(&report).unwrap();
    let _ = std::fs::remove_file(&report);
    assert_eq!(code, 1);
    assert!(out.is_empty());
    assert!(err.contains("1 name conflict(s)"));
    assert!(yaml.contains("name: \"DType\""));
    assert!(! yaml.contains("name: \"One\""));
    assert!(! output.exists());
}
#[test]
fn parse_prints_objects_with_dependencies() {
    let dir = std::env::temp_dir()
        .join(format!("rustir-cli-objects-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.rs"), "pub struct One { t: Two } pub struct Two;")
        .unwrap();
    let (code, out, _) = invoke(&["parse", dir.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.contains("struct One") && out.contains("-> Two"));
}
#[test]
fn edges_file_replaces_provisional_dependencies() {
    let dir = std::env::temp_dir()
        .join(format!("rustir-cli-edges-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.rs"), "pub struct One { t: Two } pub struct Two;")
        .unwrap();
    let edges = dir.join("edges.txt");
    std::fs::write(&edges, "One\tstd::fmt::Display\nTwo\t\n").unwrap();
    let (code, out, _) = invoke(
        &["parse", dir.to_str().unwrap(), "--edges", edges.to_str().unwrap()],
    );
    assert_eq!(code, 0);
    assert!(out.contains("struct One -> std::fmt::Display\n"));
    assert!(out.contains("struct Two\n"));
}
#[test]
fn missing_edges_file_exits_with_one() {
    let dir = std::env::temp_dir()
        .join(format!("rustir-cli-noedges-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let missing = dir.join("absent.txt");
    let (code, _, err) = invoke(
        &["parse", dir.to_str().unwrap(), "--edges", missing.to_str().unwrap()],
    );
    assert_eq!(code, 1);
    assert!(err.contains("not found"));
}
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("rustir-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
#[test]
fn render_writes_a_layered_crate() {
    let dir = scratch("render-in");
    let target = scratch("render-out").join("crate");
    std::fs::write(
            dir.join("a.rs"),
            "pub struct One { t: Two }\nstruct Two {\n    a: u8,\n    b: u8,\n    c: u8,\n    d: u8,\n    e: u8,\n    f: u8,\n    g: u8,\n    h: u8,\n}",
        )
        .unwrap();
    let (code, out, err) = invoke(
        &["render", dir.to_str().unwrap(), "--out", target.to_str().unwrap()],
    );
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(out.starts_with("wrote 2 modules to "));
    let lib = std::fs::read_to_string(target.join("src/lib.rs")).unwrap();
    assert!(lib.contains("pub(crate) mod a;") && ! lib.contains("pub use"));
    let one = std::fs::read_to_string(target.join("src/a/one/one.rs")).unwrap();
    assert!(one.starts_with("use crate::a::one::a::two::Two;"));
    assert!(target.join("src/a/one/a/two.rs").is_file());
}
#[test]
fn render_refuses_a_foreign_directory() {
    let dir = scratch("refuse-in");
    let target = scratch("refuse-out");
    std::fs::write(dir.join("a.rs"), "pub struct One;").unwrap();
    std::fs::write(target.join("keep.txt"), "x").unwrap();
    let (code, out, err) = invoke(
        &["render", dir.to_str().unwrap(), "--out", target.to_str().unwrap()],
    );
    assert_eq!(code, 1);
    assert!(out.is_empty());
    assert!(err.contains("target directory is not empty"));
}
#[test]
fn render_sources_only_keeps_the_manifest() {
    let dir = scratch("only-in");
    let target = scratch("only-out");
    std::fs::write(dir.join("a.rs"), "pub struct One;").unwrap();
    std::fs::write(target.join("Cargo.toml"), "[package]\nname = \"mine\"\n").unwrap();
    let (code, _, err) = invoke(
        &[
            "render",
            dir.to_str().unwrap(),
            "--out",
            target.to_str().unwrap(),
            "--sources-only",
        ],
    );
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(target.join("src/a/one.rs").is_file());
    assert_eq!(
        std::fs::read_to_string(target.join("Cargo.toml")).unwrap(),
        "[package]\nname = \"mine\"\n"
    );
}
#[test]
fn fold_below_decides_whether_small_objects_get_their_own_module() {
    let source = "pub fn run() { limit(); }\nfn limit() {}\n";
    let render = |name: &str, fold_below: &str| {
        let dir = scratch(&format!("{name}-in"));
        let target = scratch(&format!("{name}-out")).join("crate");
        std::fs::write(dir.join("a.rs"), source).unwrap();
        let (code, _, err) = invoke(
            &[
                "render",
                dir.to_str().unwrap(),
                "--out",
                target.to_str().unwrap(),
                "--fold-below",
                fold_below,
            ],
        );
        assert_eq!((code, err.as_str()), (0, ""));
        target.join("src").join("a").join("run").join("a").join("limit.rs").is_file()
    };
    assert!(! render("fold-default", "10"));
    assert!(render("fold-off", "0"));
}
#[test]
fn render_writes_test_only_objects_to_a_report_without_changing_stdout() {
    let dir = scratch("test-only-in");
    let target = scratch("test-only-out").join("crate");
    let source = dir.join("a.rs");
    let report = target.join("test-only-objects.txt");
    std::fs::write(
            &source,
            "fn zed() {}\nfn alpha() { zed(); }\nfn beta() {}\nfn unused() {}\n#[test]\nfn check() { alpha(); beta(); }\n",
        )
        .unwrap();
    let args = ["render", dir.to_str().unwrap(), "--out", target.to_str().unwrap()];
    let (code, out, err) = invoke(&args);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(out, format!("wrote 5 modules to {}\n", target.display()));
    assert_eq!(std::fs::read_to_string(& report).unwrap(), "alpha\nzed\nbeta\n");
    let sources_only = [args.as_slice(), &["--sources-only", "--fold-below", "0"]]
        .concat();
    std::fs::write(&report, "stale\n").unwrap();
    let (code, unfolded, err) = invoke(&sources_only);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(out, unfolded);
    assert_eq!(std::fs::read_to_string(& report).unwrap(), "zed\nalpha\nbeta\n");
    std::fs::write(&source, "fn alpha() {}\n").unwrap();
    let (code, _, err) = invoke(&sources_only);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(std::fs::read_to_string(& report).unwrap(), "");
}
#[test]
fn render_sources_only_without_manifest_exits_with_one() {
    let dir = scratch("only-missing-in");
    let target = scratch("only-missing-out");
    std::fs::write(dir.join("a.rs"), "pub struct One;").unwrap();
    let (code, _, err) = invoke(
        &[
            "render",
            dir.to_str().unwrap(),
            "--out",
            target.to_str().unwrap(),
            "--sources-only",
        ],
    );
    assert_eq!(code, 1);
    assert!(err.starts_with("error: not found: "));
}
#[test]
fn render_without_output_exits_with_two() {
    let (code, _, err) = invoke(&["render", "/p"]);
    assert_eq!(code, 2);
    assert!(err.contains("--out"));
}
#[test]
fn render_of_a_missing_project_exits_with_one() {
    let (code, _, err) = invoke(
        &["render", "/nonexistent/rustir/project", "--out", "/tmp/rustir-unused"],
    );
    assert_eq!(code, 1);
    assert!(err.starts_with("error: not found: "));
}
