use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::env::var_os;
use std::fs::{create_dir_all, read_to_string, remove_dir_all, write};
fn tmp() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}
fn fresh(name: &str) -> PathBuf {
    let dir = tmp().join(format!("render-{name}"));
    let _ = remove_dir_all(&dir);
    create_dir_all(&dir).unwrap();
    dir
}
fn write_fixture(dir: &Path, relative: &str, text: &str) {
    let file = dir.join(relative);
    create_dir_all(file.parent().unwrap()).unwrap();
    write(file, text).unwrap();
}
fn rustir(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rustir")).args(args).output().unwrap()
}
fn cargo(subcommand: &[&str], crate_dir: &Path) -> Output {
    let program = var_os("CARGO").unwrap_or_else(|| "cargo".into());
    Command::new(program)
        .args(subcommand)
        .args(["--offline", "--manifest-path"])
        .arg(crate_dir.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", tmp().join("render-target"))
        .output()
        .unwrap()
}
fn render(project: &Path, output: &Path, edges: Option<&Path>) {
    let mut args = vec![
        "render", project.to_str().unwrap(), "--out", output.to_str().unwrap()
    ];
    if let Some(edges) = edges {
        args.extend(["--edges", edges.to_str().unwrap()]);
    }
    let result = rustir(&args);
    let stderr = String::from_utf8_lossy(&result.stderr).into_owned();
    assert!(result.status.success(), "render failed: {stderr}");
}
fn demo_edges() -> PathBuf {
    let dir = fresh("demo-edges");
    let lines = [
        "Shape\tstd::collections::BTreeMap",
        "impl Shape\tShape",
        "impl Shape::new\tShape",
        "impl Shape::new\tclamp",
        "impl Shape::new\tstd::collections::BTreeMap",
        "impl Shape::secret\t",
        "impl Shape::total\tdouble",
        "impl Shape::total\timpl Shape::secret",
        "impl fmt::Display for Shape\tShape",
        "impl fmt::Display for Shape\tstd::fmt",
        "impl fmt::Display for Shape\tstd::fmt::Display",
        "impl fmt::Display for Shape::fmt\tstd::fmt::Formatter",
        "impl fmt::Display for Shape::fmt\tstd::fmt::Result",
    ];
    write_fixture(&dir, "edges.tsv", &format!("{}\n", lines.join("\n")));
    dir.join("edges.tsv")
}
fn demo_project(dir: &Path) {
    write_fixture(
        dir,
        "Cargo.toml",
        "[package]\nname = \"demo-app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write_fixture(
        dir,
        "src/lib.rs",
        "mod model;\nmod shapes;\nmod util;\n#[macro_use]\nmod macros;\npub use model::Shape;\npub use shapes::{describe, Kind};\n",
    );
    write_fixture(
        dir,
        "src/macros.rs",
        "macro_rules! double {\n    ($x:expr) => {\n        $x * 2\n    };\n}\n",
    );
    write_fixture(
        dir,
        "src/model.rs",
        "use std::collections::BTreeMap;\nuse std::fmt;\n\nuse crate::util::clamp;\n\npub struct Shape {\n    name: String,\n    sides: u32,\n    tags: BTreeMap<String, u32>,\n}\n\nimpl Shape {\n    pub fn new(name: &str, sides: u32) -> Self {\n        Shape { name: name.to_string(), sides: clamp(sides), tags: BTreeMap::new() }\n    }\n\n    fn secret(&self) -> u32 {\n        self.sides + self.tags.len() as u32\n    }\n\n    pub fn total(&self) -> u32 {\n        double!(self.secret())\n    }\n}\n\nimpl fmt::Display for Shape {\n    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {\n        write!(f, \"{}:{}\", self.name, self.sides)\n    }\n}\n",
    );
    write_fixture(
        dir,
        "src/util.rs",
        "const LIMIT: u32 = 12;\n\npub fn clamp(value: u32) -> u32 {\n    if value > LIMIT {\n        LIMIT\n    } else {\n        value\n    }\n}\n",
    );
    write_fixture(
        dir,
        "src/shapes.rs",
        "use crate::model::Shape;\nuse crate::util::clamp;\n\n#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub enum Kind {\n    Triangle,\n    Square,\n}\n\npub fn describe(shape: &Shape) -> String {\n    format!(\"{shape} total={}\", shape.total())\n}\n\npub(super) fn corners(kind: Kind) -> u32 {\n    match kind {\n        Kind::Triangle => clamp(3),\n        Kind::Square => 4,\n    }\n}\n",
    );
    write_fixture(
        dir,
        "src/main.rs",
        "use demo_app::describe;\nuse demo_app::Shape;\n\nfn main() {\n    let shape = Shape::new(\"tri\", 3);\n    println!(\"{}\", describe(&shape));\n    println!(\"{}\", demo_app::Kind::Square as u8);\n}\n",
    );
}
#[test]
fn rendered_demo_project_compiles_and_behaves_like_the_original() {
    let project = fresh("demo-in");
    let output = fresh("demo-out").join("crate");
    demo_project(&project);
    render(&project, &output, Some(&demo_edges()));
    let run = cargo(&["run", "--quiet"], &output);
    let stderr = String::from_utf8_lossy(&run.stderr).into_owned();
    assert!(run.status.success(), "generated crate failed: {stderr}");
    assert_eq!(String::from_utf8(run.stdout).unwrap(), "tri:3 total=6\n1\n");
}
#[test]
fn local_enum_variant_imports_survive_rendering_with_and_without_edges() {
    let project = fresh("variant-in");
    write_fixture(
        &project,
        "Cargo.toml",
        "[package]\nname = \"variant-demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write_fixture(&project, "src/lib.rs", "mod ops;\npub use ops::check;\n");
    write_fixture(
        &project,
        "src/ops.rs",
        "use self::{Op::{Add, Mul}, Failure::{Mismatch as Bad, Overflow}};\n\
         enum Op { Add, Mul }\n\
         enum Failure { Mismatch(u8), Overflow }\n\
         pub fn check() -> Result<(), u8> {\n\
             let error = match Add { Add => Bad(7), Mul => Overflow };\n\
             match error { Bad(n) => Err(n), Overflow => Ok(()) }\n\
         }\n",
    );
    write_fixture(&project, "edges.tsv", "check\t\n");
    let edges = project.join("edges.tsv");
    for (name, edges) in [
        ("variant-parsed", None),
        ("variant-edges", Some(edges.as_path())),
    ] {
        let output = fresh(name).join("crate");
        render(&project, &output, edges);
        let second = output.with_file_name("rerendered");
        render(&output, &second, None);
        for generated in [output, second] {
            write_fixture(
                &generated,
                "tests/consumer.rs",
                "#[test]\nfn result() { assert_eq!(variant_demo::check(), Err(7)); }\n",
            );
            let run = cargo(&["test", "--quiet"], &generated);
            let stderr = String::from_utf8_lossy(&run.stderr);
            assert!(run.status.success(), "{}: {stderr}", generated.display());
        }
    }
}
#[test]
fn rendering_keeps_cargo_bins_out_of_the_library() {
    let project = fresh("bin-consumer");
    write_fixture(
        &project,
        "Cargo.toml",
        "[package]\nname = \"bin-consumer\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write_fixture(&project, "src/lib.rs", "pub fn value() -> u8 { 7 }");
    let main = "mod helper; fn main() { assert_eq!(helper::value(), 7); }";
    let helper = "pub fn value() -> u8 { bin_consumer::value() }";
    write_fixture(&project, "src/bin/client/main.rs", main);
    write_fixture(&project, "src/bin/client/helper.rs", helper);
    write_fixture(&project, "edges.tsv", "main\tvalue\nvalue\t\n");
    let edges = project.join("edges.tsv");
    let output = project.join("rendered");
    render(&project, &output, Some(&edges));
    assert!(! output.join("src/bin").exists());
    assert!(! output.join("src/main.rs").exists());
    let target = fresh("bin-sources-only");
    let manifest = read_to_string(project.join("Cargo.toml")).unwrap();
    write_fixture(&target, "Cargo.toml", &manifest);
    write_fixture(&target, "src/bin/stale.rs", "fn main() {}");
    write_fixture(&project, "src/bin/client/data.txt", "asset\n");
    let path = project.to_str().unwrap();
    let source = project.join("src");
    let result = rustir(
        &[
            "render",
            source.to_str().unwrap(),
            "--out",
            target.to_str().unwrap(),
            "--sources-only",
            "--edges",
            edges.to_str().unwrap(),
        ],
    );
    assert!(result.status.success(), "{}", String::from_utf8_lossy(& result.stderr));
    assert!(! target.join("src/bin/stale.rs").exists());
    assert_eq!(read_to_string(target.join("Cargo.toml")).unwrap(), manifest);
    for (name, contents) in [
        ("main.rs", main),
        ("helper.rs", helper),
        ("data.txt", "asset\n"),
    ] {
        assert_eq!(
            read_to_string(target.join("src/bin/client").join(name)).unwrap(), contents
        );
    }
    let run = cargo(&["run", "--quiet", "--bin", "client"], &target);
    assert!(run.status.success(), "{}", String::from_utf8_lossy(& run.stderr));
    let result = rustir(
        &[
            "render",
            path,
            "--out",
            path,
            "--sources-only",
            "--edges",
            edges.to_str().unwrap(),
        ],
    );
    assert!(result.status.success(), "{}", String::from_utf8_lossy(& result.stderr));
    assert_eq!(read_to_string(project.join("src/bin/client/main.rs")).unwrap(), main);
    assert_eq!(
        read_to_string(project.join("src/bin/client/helper.rs")).unwrap(), helper
    );
    let run = cargo(&["run", "--quiet", "--bin", "client"], &project);
    assert!(run.status.success(), "{}", String::from_utf8_lossy(& run.stderr));
}
#[test]
fn nested_macro_calls_survive_missing_compiler_edges() {
    let project = fresh("macro-edges");
    write_fixture(
        &project,
        "Cargo.toml",
        "[package]\nname = \"macro-edges\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write_fixture(
        &project,
        "src/lib.rs",
        "macro_rules! piece { () => { \"edge\" } }\npub const TEXT: &str = concat!(piece!(), \"s\");\n",
    );
    write_fixture(&project, "edges.tsv", "TEXT\t\n");
    let output = fresh("macro-rendered").join("crate");
    render(&project, &output, Some(&project.join("edges.tsv")));
    write_fixture(
        &output,
        "tests/consumer.rs",
        "#[test] fn text() { assert_eq!(macro_edges::TEXT, \"edges\"); }",
    );
    let result = cargo(&["test", "--quiet"], &output);
    assert!(result.status.success(), "{}", String::from_utf8_lossy(& result.stderr));
}
#[test]
fn replacing_sources_preserves_the_facade_for_cargo_consumers() {
    let fixture = fresh("facade");
    let manifest = "[package]\nname = \"facade-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[lib]\nname = \"facade_api\"\npath = \"src/lib.rs\"\n";
    write_fixture(&fixture, "Cargo.toml", manifest);
    write_fixture(
        &fixture,
        "src/lib.rs",
        "mod inner; pub use crate::inner::{Value as a, Value as PublicValue}; #[cfg(any())] pub fn unavailable() {} pub fn direct() -> u32 { 3 }",
    );
    write_fixture(
        &fixture,
        "src/inner.rs",
        "pub struct Value { pub number: u32 } impl Value { pub const DEFAULT: u32 = 7; pub fn new() -> Self { Self { number: Self::DEFAULT } } }",
    );
    let example = "use facade_api::{a, direct}; fn main() { assert_eq!(a::new().number + direct(), 10); }";
    let test = "use facade_api::PublicValue; #[test] fn value() { assert_eq!(PublicValue::new().number, PublicValue::DEFAULT); }";
    write_fixture(&fixture, "examples/demo.rs", example);
    write_fixture(&fixture, "tests/consumer.rs", test);
    let path = fixture.to_str().unwrap();
    let render = rustir(&["render", path, "--out", path, "--sources-only"]);
    assert!(render.status.success(), "{}", String::from_utf8_lossy(& render.stderr));
    assert!(! fixture.join("src/main.rs").exists());
    for (name, original) in [
        ("Cargo.toml", manifest),
        ("examples/demo.rs", example),
        ("tests/consumer.rs", test),
    ] {
        assert_eq!(fs::read_to_string(fixture.join(name)).unwrap(), original);
    }
    for args in [["run", "--example", "demo"], ["test", "--test", "consumer"]] {
        let output = cargo(&args, &fixture);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(& output.stderr));
    }
}
#[test]
fn rendering_twice_into_the_same_directory_is_stable() {
    let project = fresh("twice-in");
    let output = fresh("twice-out").join("crate");
    demo_project(&project);
    render(&project, &output, None);
    let first = read_to_string(output.join("src/lib.rs")).unwrap();
    render(&project, &output, None);
    assert_eq!(fs::read_to_string(output.join("src/lib.rs")).unwrap(), first);
}
