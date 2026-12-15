use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;
use std::env::var_os;
use std::fs::{create_dir_all, read_dir, read_to_string, remove_dir_all, write};
fn tmp() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}
fn fresh(name: &str) -> PathBuf {
    let dir = tmp().join(format!("arch-{name}"));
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
        .env("CARGO_TARGET_DIR", tmp().join("arch-target"))
        .output()
        .unwrap()
}
fn demo_project(dir: &Path) {
    let files = [
        (
            "Cargo.toml",
            "[package]\nname = \"arch-demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "src/lib.rs",
            "#[macro_use]\nmod macros;\nmod base;\nmod helper;\nmod mid;\nmod top;\npub use crate::top::top;\n",
        ),
        (
            "src/macros.rs",
            "macro_rules! twice {\n    ($x:expr) => {\n        $x * 2\n    };\n}\n",
        ),
        ("src/base.rs", "pub fn base() -> u32 {\n    1\n}\n"),
        ("src/helper.rs", "pub fn helper() -> u32 {\n    twice!(5)\n}\n"),
        (
            "src/mid.rs",
            "use crate::base::base;\n\npub fn mid() -> u32 {\n    base() + 1\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn mid_adds_one() {\n        assert_eq!(mid(), 2);\n    }\n}\n",
        ),
        (
            "src/top.rs",
            "use crate::base::base;\nuse crate::helper::helper;\nuse crate::mid::mid;\n\npub fn top() -> u32 {\n    mid() + helper() + base()\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn top_sums_all_parts() {\n        assert_eq!(top(), 13);\n    }\n}\n",
        ),
        (
            "src/main.rs",
            "use arch_demo::top;\n\nfn main() {\n    println!(\"{}\", top());\n}\n",
        ),
    ];
    for (relative, text) in files {
        write_fixture(dir, relative, text);
    }
}
fn render_demo(name: &str) -> PathBuf {
    let project = fresh(&format!("{name}-in"));
    let output = fresh(&format!("{name}-out")).join("crate");
    demo_project(&project);
    let result = rustir(
        &["render", project.to_str().unwrap(), "--out", output.to_str().unwrap()],
    );
    let stderr = String::from_utf8_lossy(&result.stderr).into_owned();
    assert!(result.status.success(), "render failed: {stderr}");
    output
}
fn rendered() -> &'static Path {
    static OUTPUT: OnceLock<PathBuf> = OnceLock::new();
    OUTPUT.get_or_init(|| render_demo("shared"))
}
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}
fn sources(src: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    rust_files(src, &mut files);
    files.sort();
    files
}
fn directories(dir: &Path, out: &mut Vec<PathBuf>) {
    out.push(dir.to_path_buf());
    for entry in read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            directories(&path, out);
        }
    }
}
fn file_name(path: &Path) -> &str {
    path.file_name().unwrap().to_str().unwrap()
}
fn is_layer(name: &str) -> bool {
    !name.is_empty() && name.len() <= 2
        && name.bytes().all(|byte| byte.is_ascii_lowercase())
}
fn in_test_dir(path: &Path) -> bool {
    let named = |dir: Option<&Path>| {
        dir.and_then(Path::file_name).is_some_and(|name| name == "test")
    };
    named(path.parent()) || named(path.parent().and_then(Path::parent))
}
fn is_non_leaf(path: &Path) -> bool {
    matches!(file_name(path), "mod.rs" | "lib.rs")
}
fn is_leaf(path: &Path) -> bool {
    !in_test_dir(path) && !is_non_leaf(path) && file_name(path) != "main.rs"
}
fn module_of(src: &Path, file: &Path) -> Vec<String> {
    let relative = file.strip_prefix(src).unwrap().with_extension("");
    let mut parts: Vec<String> = relative
        .components()
        .map(|part| part.as_os_str().to_str().unwrap().to_string())
        .filter(|part| part != "test")
        .collect();
    if parts.last().is_some_and(|last| last == "mod") {
        parts.pop();
    }
    parts
}
fn crate_imports(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix("use crate::"))
        .map(|rest| rest.trim_end_matches(';'))
        .map(|path| path.split(" as ").next().unwrap())
        .map(|path| {
            let mut parts: Vec<String> = path.split("::").map(str::to_string).collect();
            parts.pop();
            parts
        })
        .collect()
}
fn is_below(target: &[String], own: &[String]) -> bool {
    for (wanted, current) in target.iter().zip(own) {
        if wanted == current {
            continue;
        }
        return match (is_layer(wanted), is_layer(current)) {
            (true, true) => wanted < current,
            (false, true) => false,
            _ => true,
        };
    }
    true
}
fn path(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| part.to_string()).collect()
}
fn relative_files(src: &Path) -> Vec<String> {
    sources(src)
        .iter()
        .map(|file| file.strip_prefix(src).unwrap().to_str().unwrap().to_string())
        .collect()
}
#[test]
fn the_ordering_rule_only_accepts_lower_layers() {
    assert!(is_below(& path(& ["a", "x"]), & path(& ["b", "y"])));
    assert!(! is_below(& path(& ["b", "x"]), & path(& ["a", "y"])));
    assert!(is_below(& path(& ["a", "p", "a", "x"]), & path(& ["a", "p", "p"])));
    assert!(! is_below(& path(& ["a", "p", "p"]), & path(& ["a", "p", "a", "x"])));
    assert!(is_below(& path(& ["a", "x"]), & path(& ["a", "x"])));
}
#[test]
fn the_demo_is_arranged_topologically_with_exclusive_dependencies_below_their_user() {
    let mut expected = vec![
        "a/mod.rs", "a/main_/mod.rs", "a/main_/main_.rs", "a/main_/a/mod.rs",
        "a/main_/a/top/mod.rs", "a/main_/a/top/top.rs", "a/main_/a/top/test/top.rs",
        "a/main_/a/top/test/top/top_sums_all_parts.rs", "a/main_/a/top/a/mod.rs",
        "a/main_/a/top/a/base.rs", "a/main_/a/top/a/helper/mod.rs",
        "a/main_/a/top/a/helper/helper.rs", "a/main_/a/top/a/helper/a/mod.rs",
        "a/main_/a/top/a/helper/a/twice.rs", "a/main_/a/top/b/mod.rs",
        "a/main_/a/top/b/mid.rs", "a/main_/a/top/b/test/mid.rs",
        "a/main_/a/top/b/test/mid/mid_adds_one.rs", "lib.rs", "main.rs",
    ];
    expected.sort_unstable();
    let mut found = relative_files(&rendered().join("src"));
    found.sort_unstable();
    assert_eq!(found, expected);
}
#[test]
fn layers_are_numbered_with_consecutive_letters_in_every_directory() {
    let mut dirs = Vec::new();
    directories(&rendered().join("src"), &mut dirs);
    for dir in dirs {
        let mut layers: Vec<String> = read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_dir() && is_layer(file_name(path)))
            .map(|path| file_name(&path).to_string())
            .collect();
        layers.sort();
        let expected: Vec<String> = (0..layers.len())
            .map(|number| char::from(b'a' + number as u8).to_string())
            .collect();
        assert_eq!(layers, expected, "{}", dir.display());
    }
}
#[test]
fn non_leaf_modules_only_declare_and_reexport() {
    let src = rendered().join("src");
    for file in sources(&src).iter().filter(|file| is_non_leaf(file)) {
        let text = read_to_string(file).unwrap();
        for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
            let declaration = ["mod ", "pub mod ", "pub(crate) mod ", "use ", "pub use "]
                .iter()
                .any(|start| line.starts_with(start)) && line.ends_with(';');
            let attribute = line.starts_with("#[") && line.ends_with(']')
                || line.starts_with("#![") && line.ends_with(']');
            assert!(
                declaration || attribute, "{}: unexpected line {line}", file.display()
            );
        }
    }
}
#[test]
fn tests_live_in_the_test_folder_of_their_module() {
    let src = rendered().join("src");
    let files = sources(&src);
    let mut with_tests = 0;
    for leaf in files.iter().filter(|file| is_leaf(file)) {
        let name = file_name(leaf).trim_end_matches(".rs");
        let text = read_to_string(leaf).unwrap();
        let test_file = leaf.parent().unwrap().join("test").join(format!("{name}.rs"));
        let block = format!("#[cfg(test)]\n#[path = \"test/{name}.rs\"]\nmod tests;\n");
        assert_eq!(text.ends_with(& block), test_file.is_file(), "{}", leaf.display());
        with_tests += usize::from(test_file.is_file());
    }
    assert_eq!(with_tests, 2);
    for test_file in files.iter().filter(|file| in_test_dir(file)) {
        let parent = test_file.parent().unwrap();
        let leaf = if file_name(parent) == "test" {
            parent.parent().unwrap().join(file_name(test_file))
        } else {
            parent
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .join(format!("{}.rs", file_name(parent)))
        };
        assert!(leaf.is_file(), "orphan test file {}", test_file.display());
    }
}
#[test]
fn hosted_test_files_inherit_the_test_cfg() {
    let input = fresh("hosted-test-cfg");
    let output = input.join("rendered");
    write_fixture(
        &input,
        "Cargo.toml",
        "[package]\nname = \"hosted-test-cfg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write_fixture(
        &input,
        "src/lib.rs",
        r#"pub fn anchor() -> u32 {
    #[cfg(test)]
    let _guard = 0;
    2
}

#[cfg(test)]
fn test_helper() -> u32 { anchor() }

#[cfg(all(test, unix))]
fn unix_helper() -> u32 { test_helper() }

#[cfg(test)]
#[test]
fn checks_anchor() {
    #[cfg(test)]
    let got = test_helper();
    assert_eq!(got, 2);
    #[cfg(all(test, unix))]
    assert_eq!(unix_helper(), 2);
}
"#,
    );
    let result = rustir(
        &["render", input.to_str().unwrap(), "--out", output.to_str().unwrap()],
    );
    assert!(result.status.success(), "{}", String::from_utf8_lossy(& result.stderr));
    for file in sources(&output.join("src")) {
        let text = read_to_string(&file).unwrap();
        if in_test_dir(&file) {
            assert!(! text.contains("#[cfg(test)]"), "{}: {text}", file.display());
            assert!(! text.contains("#[cfg(all(test,"), "{}: {text}", file.display());
            if file_name(&file) == "checks_anchor.rs" {
                assert!(text.contains("#[cfg(unix)]\nuse crate::"), "{text}");
                assert!(
                    text.contains("    #[cfg(unix)]\n    assert_eq!(unix_helper(), 2);"),
                    "{text}"
                );
            }
        } else if file_name(&file) == "anchor.rs" {
            assert!(text.contains("    #[cfg(test)]\n    let _guard = 0;"), "{text}");
            assert!(
                text.contains("#[cfg(test)]\n#[path = \"test/anchor.rs\"]\nmod tests;"),
                "{text}"
            );
        }
    }
    let tests = cargo(&["test", "--quiet"], &output);
    let report = String::from_utf8_lossy(&tests.stdout);
    let stderr = String::from_utf8_lossy(&tests.stderr);
    assert!(tests.status.success(), "generated tests failed: {report}{stderr}");
    assert!(report.contains("1 passed"), "{report}");
}
#[test]
fn every_test_has_its_own_isolated_file() {
    let src = rendered().join("src");
    let mut isolated = 0;
    for file in sources(&src).iter().filter(|file| in_test_dir(file)) {
        let parent = file.parent().unwrap();
        let text = read_to_string(file).unwrap();
        if file_name(parent) == "test" {
            let stem = file_name(file).trim_end_matches(".rs");
            assert!(
                text.lines().all(| line | line.starts_with("#[") || line
                .starts_with("pub(crate) mod "))
            );
            assert_eq!(
                text.matches("#[path = \"").count(), text.matches(& format!("{stem}/"))
                .count()
            );
        } else {
            assert!(! text.contains("use super::"), "{}", file.display());
            assert_eq!(text.matches("#[test]").count(), 1, "{}", file.display());
            isolated += 1;
        }
    }
    assert_eq!(isolated, 2);
}
#[test]
fn dependencies_never_point_upwards() {
    let src = rendered().join("src");
    let mut checked = 0;
    for file in sources(&src).iter().filter(|file| !is_non_leaf(file)) {
        if file_name(file) == "main.rs" {
            continue;
        }
        let own = module_of(&src, file);
        for target in crate_imports(&read_to_string(file).unwrap()) {
            checked += 1;
            assert!(is_below(& target, & own), "{}: imports {target:?}", file.display());
        }
    }
    assert!(checked >= 5);
}
#[test]
fn use_paths_are_direct_and_contain_no_alias_chains() {
    let src = rendered().join("src");
    for file in sources(&src) {
        let text = read_to_string(&file).unwrap();
        for line in text.lines().map(str::trim).filter(|line| line.starts_with("use ")) {
            assert!(! line.contains(" as "), "{}: alias in {line}", file.display());
        }
    }
}
#[test]
fn the_rendered_crate_runs_and_passes_its_tests() {
    let run = cargo(&["run", "--quiet"], rendered());
    let stderr = String::from_utf8_lossy(&run.stderr).into_owned();
    assert!(run.status.success(), "generated crate failed: {stderr}");
    assert_eq!(String::from_utf8(run.stdout).unwrap(), "13\n");
    let tests = cargo(&["test", "--quiet"], rendered());
    let report = String::from_utf8_lossy(&tests.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&tests.stderr).into_owned();
    assert!(tests.status.success(), "generated tests failed: {report}{stderr}");
    assert!(report.contains("2 passed"), "{report}");
}
#[test]
fn rendering_twice_produces_identical_trees() {
    let first = render_demo("repeat-one");
    let second = render_demo("repeat-two");
    let (left, right) = (first.join("src"), second.join("src"));
    let names = relative_files(&left);
    assert_eq!(names, relative_files(& right));
    for name in names {
        assert_eq!(
            fs::read_to_string(left.join(& name)).unwrap(), fs::read_to_string(right
            .join(& name)).unwrap(), "{name}"
        );
    }
}
#[test]
fn cfg_gates_stay_stable_when_rendered_output_is_rendered_again() {
    let dir = fresh("cfg-roundtrip");
    let mut input = dir.join("original");
    write_fixture(
        &input,
        "Cargo.toml",
        "[package]\nname = \"cfg-roundtrip\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write_fixture(
        &input,
        "src/lib.rs",
        "#[cfg(target_os = \"linux\")]\nmod platform;\n\n#[cfg(unix)]\npub use crate::platform::run;\n",
    );
    write_fixture(
        &input,
        "src/platform.rs",
        "#[cfg(target_os = \"linux\")]\npub fn run() {}\n",
    );
    let mut outputs = Vec::new();
    for pass in 0..3 {
        let output = dir.join(format!("pass-{pass}"));
        let result = rustir(
            &["render", input.to_str().unwrap(), "--out", output.to_str().unwrap()],
        );
        assert!(result.status.success(), "{}", String::from_utf8_lossy(& result.stderr));
        let src = output.join("src");
        let files: Vec<_> = relative_files(&src)
            .into_iter()
            .map(|name| (name.clone(), read_to_string(src.join(name)).unwrap()))
            .collect();
        outputs.push(files);
        input = output;
    }
    assert_eq!(outputs[0], outputs[1]);
    assert_eq!(outputs[1], outputs[2]);
    assert!(
        outputs[0].iter().any(| (_, text) | text
        .contains("#[cfg(target_os = \"linux\")]\npub(crate) mod run;"))
    );
    assert!(
        outputs[0].iter().any(| (name, text) | name == "lib.rs" && text
        .contains("#[cfg(all(target_os = \"linux\", unix))]\npub use "))
    );
}
