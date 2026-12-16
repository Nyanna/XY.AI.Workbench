use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
const SAMPLE: &str = r#"
pub mod resident {
    use std::collections::HashMap;
    use std::fmt::Result as FmtResult;
    use std::result::Result;

    pub fn distinct_results(value: Result<(), u8>) -> FmtResult {
        let _ = value;
        Ok(())
    }

    pub fn qualified_result() -> std::fmt::Result {
        Ok(())
    }

    pub mod formatting {
        use std::fmt::Result;
        use std::fmt::Result as FmtResult;

        pub fn both_spellings(value: Result) -> FmtResult {
            value
        }
    }

    pub struct Config;
    pub trait Loader {
        fn load(&self) -> Config;
    }
    impl Loader for Vec<u8> {
        fn load(&self) -> Config {
            Config
        }
    }
    pub struct Holder {
        pub map: HashMap<u8, Config>,
    }
    pub fn run(v: Vec<u8>) -> Config {
        v.load()
    }
    pub fn unrelated() -> u8 {
        1
    }
    pub use self::Config as Settings;
    pub fn aliased(_: Settings) -> Settings {
        Settings
    }
    pub fn spelled_plainly(_: Config) {}
    pub struct Limits {
        pub max: u8,
    }
    const DEFAULT_MAX: u8 = 16;
    pub trait Describe {
        fn describe(&self) -> u8;
    }
    impl Default for Limits {
        fn default() -> Self {
            Limits { max: DEFAULT_MAX }
        }
    }
    impl Describe for Limits {
        fn describe(&self) -> u8 {
            self.max
        }
    }
    pub struct Hidden {
        pub n: u8,
    }
    pub struct Store {
        hidden: Hidden,
    }
    impl Store {
        pub fn get(&self) -> &Hidden {
            &self.hidden
        }
    }
    pub fn reads(store: &Store) -> u8 {
        let hidden = store.get();
        hidden.n
    }
    pub type Slot = u64;
    impl From<Config> for Slot {
        fn from(_: Config) -> Self {
            0
        }
    }
}
pub fn outside() -> resident::Config {
    resident::Config
}
"#;
fn run(name: &str, prefix: &str) -> String {
    let dir = sample_dir(name);
    fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
        )
        .unwrap();
    fs::write(dir.join("src/lib.rs"), SAMPLE).unwrap();
    collect_edges(&dir, prefix)
}
fn sample_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("rustir-driver-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    dir
}
fn collect_edges(dir: &Path, prefix: &str) -> String {
    let out = dir.join("edges.txt");
    let status = Command::new("cargo")
        .args(["check", "--lib"])
        .current_dir(dir)
        .env("RUSTC_WORKSPACE_WRAPPER", env!("CARGO_BIN_EXE_rustir-driver"))
        .env("RUSTIR_OUT", &out)
        .env("RUSTIR_PREFIX", prefix)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .status()
        .unwrap();
    assert!(status.success());
    fs::read_to_string(out).unwrap()
}
fn analyze(name: &str, prefix: &str) -> Vec<(String, String)> {
    run(name, prefix)
        .lines()
        .filter(|line| line.matches('\t').count() == 1)
        .map(|line| {
            let (owner, dependency) = line.split_once('\t').unwrap();
            (owner.to_string(), dependency.to_string())
        })
        .collect()
}
fn aliases_of(name: &str, prefix: &str) -> Vec<(String, String, String)> {
    run(name, prefix)
        .lines()
        .filter(|line| line.matches('\t').count() == 2)
        .map(|line| {
            let mut columns = line.split('\t').map(str::to_string);
            (columns.next().unwrap(), columns.next().unwrap(), columns.next().unwrap())
        })
        .collect()
}
fn deps_of<'a>(edges: &'a [(String, String)], owner: &str) -> Vec<&'a str> {
    edges
        .iter()
        .filter(|(o, d)| o == owner && !d.is_empty())
        .map(|(_, d)| d.as_str())
        .collect()
}
#[test]
fn method_calls_resolve_to_the_exact_trait() {
    let edges = analyze("trait", "resident");
    let run = deps_of(&edges, "run");
    assert!(run.contains(& "Loader"), "{run:?}");
    assert!(run.contains(& "Config"), "{run:?}");
}
#[test]
fn inferred_types_count_as_dependencies() {
    let edges = analyze("inferred", "resident");
    let reads = deps_of(&edges, "reads");
    assert!(reads.contains(& "Store"), "{reads:?}");
    assert!(reads.contains(& "Hidden"), "{reads:?}");
}
#[test]
fn method_calls_depend_on_the_method_object() {
    let edges = analyze("method_call", "resident");
    let reads = deps_of(&edges, "reads");
    assert!(reads.contains(& "impl Store::get"), "{reads:?}");
}
#[test]
fn methods_depend_on_their_impl_and_the_impl_on_its_type() {
    let edges = analyze("member_chain", "resident");
    let get = deps_of(&edges, "impl Store::get");
    assert!(get.contains(& "impl Store"), "{get:?}");
    assert!(get.contains(& "Hidden"), "{get:?}");
    let block = deps_of(&edges, "impl Store");
    assert!(block.contains(& "Store"), "{block:?}");
}
#[test]
fn foreign_trait_impl_body_counts_for_the_method() {
    let edges = analyze("colocated_body", "resident");
    let default = deps_of(&edges, "impl Default for Limits::default");
    assert!(default.contains(& "DEFAULT_MAX"), "{default:?}");
    assert!(default.contains(& "impl Default for Limits"), "{default:?}");
}
#[test]
fn local_trait_impl_header_depends_on_trait_and_type() {
    let edges = analyze("colocated_header", "resident");
    let block = deps_of(&edges, "impl Describe for Limits");
    assert!(block.contains(& "Describe"), "{block:?}");
    assert!(block.contains(& "Limits"), "{block:?}");
}
#[test]
fn impl_for_a_local_alias_depends_on_the_alias() {
    let edges = analyze("alias_owner", "resident");
    let block = deps_of(&edges, "impl From<Config> for Slot");
    assert!(block.contains(& "Slot"), "{block:?}");
    assert!(block.contains(& "Config"), "{block:?}");
}
#[test]
fn impl_for_foreign_type_depends_on_the_local_trait() {
    let edges = analyze("owner", "resident");
    assert!(deps_of(& edges, "impl Loader for Vec<u8>").contains(& "Loader"));
    assert!(deps_of(& edges, "impl Loader for Vec<u8>::load").contains(& "Config"));
}
#[test]
fn external_dependencies_are_full_paths() {
    let edges = analyze("external", "resident");
    let holder = deps_of(&edges, "Holder");
    assert!(holder.contains(& "Config"));
    assert!(
        holder.iter().any(| d | d.ends_with("HashMap") && d.contains("::")), "{holder:?}"
    );
}
#[test]
fn external_imports_follow_the_bindings_used_in_the_source() {
    let edges = analyze("external_bindings", "resident");
    let distinct = deps_of(&edges, "distinct_results");
    assert!(distinct.contains(& "std::fmt::Result as FmtResult"), "{distinct:?}");
    assert!(distinct.contains(& "std::result::Result"), "{distinct:?}");
    assert!(! distinct.contains(& "std::fmt::Result"), "{distinct:?}");
    let both = deps_of(&edges, "both_spellings");
    assert!(both.contains(& "std::fmt::Result"), "{both:?}");
    assert!(both.contains(& "std::fmt::Result as FmtResult"), "{both:?}");
    let qualified = deps_of(&edges, "qualified_result");
    assert!(
        ! qualified.iter().any(| path | path.starts_with("std::fmt::Result")),
        "{qualified:?}"
    );
}
#[test]
fn external_foreign_functions_use_their_public_path() {
    let dir = sample_dir("foreign_function");
    let foreign = dir.join("foreign");
    fs::create_dir_all(foreign.join("src")).unwrap();
    fs::write(
            foreign.join("Cargo.toml"),
            "[package]\nname = \"foreign\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
    fs::write(
            foreign.join("src/lib.rs"),
            r#"
mod bindings {
    unsafe extern "C" {
        pub fn read_value() -> i32;
    }
}
pub use bindings::read_value;
"#,
        )
        .unwrap();
    fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nforeign = { path = \"foreign\" }\n\n[workspace]\n",
        )
        .unwrap();
    fs::write(
            dir.join("src/lib.rs"),
            r#"
pub mod resident {
    use foreign::read_value;
    pub fn read() -> i32 {
        unsafe { read_value() }
    }
}
"#,
        )
        .unwrap();
    let edges = collect_edges(&dir, "resident");
    assert_eq!(edges, "read\tforeign::read_value\n");
}
#[test]
fn items_outside_the_prefix_are_not_objects() {
    let edges = analyze("prefix", "resident");
    assert!(edges.iter().all(| (owner, _) | owner != "outside"));
    assert!(edges.iter().any(| (owner, _) | owner == "unrelated"));
}
#[test]
fn renamed_paths_resolve_to_their_target_object() {
    let aliases = aliases_of("aliases", "resident");
    let expected = ("aliased".to_string(), "Config".to_string(), "Settings".to_string());
    assert!(aliases.contains(& expected));
    assert!(aliases.iter().all(| (owner, _, _) | owner != "spelled_plainly"));
    assert!(aliases.iter().all(| (_, target, alias) | target != alias));
}
