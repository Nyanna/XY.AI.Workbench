use super::*;
use crate::emit::fold::FOLD_BELOW_LINES;
use crate::ir::Object;
use std::path::PathBuf;
const BETA: &str = "//\n//\n//\n//\n//\n//\n//\n//\n//\nstruct Beta;";
const BETA_FILE: &str = "//\n//\n//\n//\n//\n//\n//\n//\n//\npub(crate) struct Beta;\n";
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("rustir-emit-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}
fn sample() -> Project {
    let mut project = Project::new(PathBuf::from("/work/demo"));
    project.binary_entry = Some("main".into());
    let objects = [
        ("Alpha", ObjectKind::Struct, "pub struct Alpha { b: Beta }", vec!["Beta"]),
        ("Beta", ObjectKind::Struct, BETA, vec![]),
        ("main", ObjectKind::Function, "fn main() {}", vec![]),
    ];
    for (name, kind, body, dependencies) in objects {
        project
            .objects
            .insert(Object {
                name: name.into(),
                kind,
                body: body.into(),
                dependencies: dependencies.into_iter().map(String::from).collect(),
            });
    }
    project
}
#[test]
fn every_object_gets_a_module_file_in_its_layer() {
    let dir = scratch("layers");
    write_crate(&sample(), &dir, FOLD_BELOW_LINES).unwrap();
    let read = |name: &str| fs::read_to_string(dir.join("src").join(name)).unwrap();
    assert_eq!(
        read("a/alpha/alpha.rs"),
        "use crate::a::alpha::a::beta::Beta;\n\nstruct Alpha { b: Beta }\n"
    );
    assert_eq!(read("a/alpha/a/beta.rs"), BETA_FILE);
    assert_eq!(read("a/main_.rs"), "pub fn main() {}\n");
}
#[test]
fn directories_only_declare_their_children() {
    let dir = scratch("declarations");
    write_crate(&sample(), &dir, FOLD_BELOW_LINES).unwrap();
    let read = |name: &str| fs::read_to_string(dir.join("src").join(name)).unwrap();
    assert_eq!(read("a/mod.rs"), "pub(crate) mod alpha;\npub mod main_;\n");
    assert_eq!(read("a/alpha/mod.rs"), "pub(crate) mod a;\npub(crate) mod alpha;\n");
    assert_eq!(read("a/alpha/a/mod.rs"), "pub(crate) mod beta;\n");
}
#[test]
fn hosted_tests_land_in_their_own_file_below_the_test_folder_of_their_module() {
    let dir = scratch("hosted");
    let mut project = sample();
    project
        .objects
        .insert(Object {
            name: "alpha_works".into(),
            kind: ObjectKind::Function,
            body: "#[test]\nfn alpha_works() {}".into(),
            dependencies: vec!["Alpha".into()],
        });
    write_crate(&project, &dir, FOLD_BELOW_LINES).unwrap();
    let module = fs::read_to_string(dir.join("src/a/alpha/alpha.rs")).unwrap();
    assert!(
        module.ends_with("\n#[cfg(test)]\n#[path = \"test/alpha.rs\"]\nmod tests;\n")
    );
    let declarations = fs::read_to_string(dir.join("src/a/alpha/test/alpha.rs"))
        .unwrap();
    assert_eq!(
        declarations, "#[path = \"alpha/alpha_works.rs\"]\npub(crate) mod alpha_works;\n"
    );
    let test = fs::read_to_string(dir.join("src/a/alpha/test/alpha/alpha_works.rs"))
        .unwrap();
    assert_eq!(
        test, "use crate::a::alpha::alpha::Alpha;\n\n#[test]\nfn alpha_works() {}\n"
    );
    assert!(! dir.join("src/a/alpha_works.rs").exists());
}
#[test]
fn small_exclusive_objects_share_the_module_of_their_user() {
    let dir = scratch("folded");
    let mut project = sample();
    project
        .objects
        .insert(Object {
            name: "Tiny".into(),
            kind: ObjectKind::Struct,
            body: "struct Tiny;".into(),
            dependencies: Vec::new(),
        });
    project.objects.set_dependencies("Alpha", vec!["Beta".into(), "Tiny".into()]);
    write_crate(&project, &dir, FOLD_BELOW_LINES).unwrap();
    let read = |name: &str| fs::read_to_string(dir.join("src").join(name)).unwrap();
    assert_eq!(
        read("a/alpha/alpha.rs"),
        "use crate::a::alpha::a::beta::Beta;\n\nstruct Alpha { b: Beta }\n\nstruct Tiny;\n"
    );
    assert_eq!(read("a/alpha/a/mod.rs"), "pub(crate) mod beta;\n");
    assert!(! dir.join("src/a/alpha/a/tiny.rs").exists());
}
fn find(dir: &Path, name: &str) -> Option<PathBuf> {
    for entry in fs::read_dir(dir).ok()? {
        let path = entry.ok()?.path();
        if path.is_dir() {
            if let Some(found) = find(&path, name) {
                return Some(found);
            }
        } else if path.file_name().is_some_and(|file| file == name) {
            return Some(path);
        }
    }
    None
}
fn with_objects(
    objects: &[(&str, ObjectKind, &str, &[&str])],
    members: &[(&str, &str)],
) -> Project {
    let mut project = Project::new(PathBuf::from("/work/demo"));
    for (name, kind, body, dependencies) in objects {
        project
            .objects
            .insert(Object {
                name: name.to_string(),
                kind: *kind,
                body: body.to_string(),
                dependencies: dependencies.iter().map(|d| d.to_string()).collect(),
            });
    }
    for (member, owner) in members {
        project.members.insert(member.to_string(), owner.to_string());
    }
    project
}
#[test]
fn method_visibility_follows_the_incoming_edges() {
    let dir = scratch("member-visibility");
    let project = with_objects(
        &[
            ("Foo", ObjectKind::Struct, "struct Foo;", &[]),
            ("impl Foo", ObjectKind::Impl, "impl Foo {}", &["Foo"]),
            (
                "impl Foo::make",
                ObjectKind::Function,
                "impl Foo {\n    fn make() -> Foo { Foo }\n}",
                &["impl Foo"],
            ),
            (
                "impl Foo::unused",
                ObjectKind::Function,
                "impl Foo {\n    fn unused() {}\n}",
                &["impl Foo"],
            ),
            (
                "run",
                ObjectKind::Function,
                "pub fn run() { Foo::make(); }",
                &["impl Foo::make"],
            ),
            (
                "walk",
                ObjectKind::Function,
                "pub fn walk() { Foo::make(); }",
                &["impl Foo::make"],
            ),
        ],
        &[("impl Foo::make", "impl Foo"), ("impl Foo::unused", "impl Foo")],
    );
    write_crate(&project, &dir, FOLD_BELOW_LINES).unwrap();
    let src = dir.join("src");
    let make = fs::read_to_string(find(&src, "impl_foo_make.rs").unwrap()).unwrap();
    assert!(
        make.contains("impl Foo {\n    pub(crate) fn make() -> Foo { Foo }\n}"), "{make}"
    );
    assert!(make.starts_with("use crate::"), "{make}");
    let unused = fs::read_to_string(find(&src, "impl_foo_unused.rs").unwrap()).unwrap();
    assert!(unused.contains("impl Foo {\n    fn unused() {}\n}"), "{unused}");
    assert!(find(& src, "impl_foo.rs").is_none());
}
#[test]
fn trait_impl_members_are_rendered_as_one_block() {
    let dir = scratch("trait-block");
    let project = with_objects(
        &[
            ("Foo", ObjectKind::Struct, "struct Foo;", &[]),
            (
                "Tr",
                ObjectKind::Trait,
                "trait Tr {\n    fn a(&self);\n    fn b(&self);\n}",
                &[],
            ),
            ("impl Tr for Foo", ObjectKind::Impl, "impl Tr for Foo {}", &["Foo", "Tr"]),
            (
                "impl Tr for Foo::a",
                ObjectKind::Function,
                "impl Tr for Foo {\n    fn a(&self) {}\n}",
                &["impl Tr for Foo"],
            ),
            (
                "impl Tr for Foo::b",
                ObjectKind::Function,
                "impl Tr for Foo {\n    fn b(&self) {}\n}",
                &["impl Tr for Foo"],
            ),
        ],
        &[
            ("impl Tr for Foo::a", "impl Tr for Foo"),
            ("impl Tr for Foo::b", "impl Tr for Foo"),
        ],
    );
    write_crate(&project, &dir, FOLD_BELOW_LINES).unwrap();
    let src = dir.join("src");
    let block = fs::read_to_string(find(&src, "impl_tr_for_foo.rs").unwrap()).unwrap();
    assert!(
        block.contains("fn a(&self) {}") && block.contains("fn b(&self) {}"), "{block}"
    );
    assert!(find(& src, "impl_tr_for_foo_a.rs").is_none());
}
#[test]
fn modules_without_tests_have_no_test_folder() {
    let dir = scratch("no-tests");
    write_crate(&sample(), &dir, FOLD_BELOW_LINES).unwrap();
    assert!(! dir.join("src/a/alpha/test").exists());
}
#[test]
fn root_files_are_written() {
    let dir = scratch("root");
    write_crate(&sample(), &dir, FOLD_BELOW_LINES).unwrap();
    let lib = fs::read_to_string(dir.join("src/lib.rs")).unwrap();
    assert!(lib.contains("pub mod a;\n"));
    assert!(! lib.contains("pub use"));
    assert_eq!(
        fs::read_to_string(dir.join("src/main.rs")).unwrap(),
        "use demo::a::main_::main;\n"
    );
    let manifest = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"demo\"") && manifest.contains("[[bin]]"));
}
#[test]
fn libraries_without_entry_point_have_no_main_file() {
    let dir = scratch("library");
    let mut project = sample();
    project.objects = crate::ir::ObjectTable::new();
    write_crate(&project, &dir, FOLD_BELOW_LINES).unwrap();
    assert!(! dir.join("src/main.rs").exists());
    assert!(dir.join("src/lib.rs").is_file());
}
#[test]
fn a_foreign_non_empty_directory_is_refused() {
    let dir = scratch("foreign");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("notes.txt"), "keep").unwrap();
    assert_eq!(
        write_crate(& sample(), & dir, FOLD_BELOW_LINES), Err(Error::TargetNotEmpty(dir
        .clone()))
    );
    assert!(dir.join("notes.txt").is_file());
}
#[test]
fn an_existing_empty_directory_is_accepted() {
    let dir = scratch("empty");
    fs::create_dir_all(&dir).unwrap();
    assert_eq!(write_crate(& sample(), & dir, FOLD_BELOW_LINES), Ok(()));
}
#[test]
fn a_generated_directory_is_regenerated_without_stale_modules() {
    let dir = scratch("again");
    write_crate(&sample(), &dir, FOLD_BELOW_LINES).unwrap();
    fs::write(dir.join("src/stale.rs"), "").unwrap();
    write_crate(&sample(), &dir, FOLD_BELOW_LINES).unwrap();
    assert!(! dir.join("src/stale.rs").exists());
    assert!(dir.join("src/a/alpha/alpha.rs").is_file());
}
#[test]
fn sources_only_requires_an_existing_manifest() {
    let dir = scratch("no-manifest");
    fs::create_dir_all(&dir).unwrap();
    assert_eq!(
        write_sources(& sample(), & dir, FOLD_BELOW_LINES), Err(Error::NotFound(dir
        .join("Cargo.toml")))
    );
    assert!(! dir.join("src").exists());
}
#[test]
fn missing_export_targets_are_reported_before_replacing_sources() {
    let dir = scratch("missing-export");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("Cargo.toml"), "[package]\nname = \"mine\"\n").unwrap();
    fs::write(dir.join("src/lib.rs"), "fn original() {}\n").unwrap();
    let mut project = sample();
    project
        .root_exports
        .push(crate::ir::RootExport {
            name: "Public".into(),
            target: "Deleted".into(),
            gate: None,
        });
    assert!(
        matches!(write_sources(& project, & dir, FOLD_BELOW_LINES),
        Err(Error::InvalidExport { .. }))
    );
    assert_eq!(
        fs::read_to_string(dir.join("src/lib.rs")).unwrap(), "fn original() {}\n"
    );
}
#[test]
fn sources_only_replaces_src_and_keeps_everything_else() {
    let dir = scratch("sources-only");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("Cargo.toml"), "[package]\nname = \"mine\"\n").unwrap();
    fs::write(dir.join("notes.txt"), "keep").unwrap();
    fs::write(dir.join("src/stale.rs"), "").unwrap();
    write_sources(&sample(), &dir, FOLD_BELOW_LINES).unwrap();
    assert_eq!(
        fs::read_to_string(dir.join("Cargo.toml")).unwrap(),
        "[package]\nname = \"mine\"\n"
    );
    assert_eq!(fs::read_to_string(dir.join("notes.txt")).unwrap(), "keep");
    assert!(! dir.join("src/stale.rs").exists());
    assert!(
        dir.join("src/a/alpha/alpha.rs").is_file() && dir.join("src/lib.rs").is_file()
    );
    assert!(! dir.join("src/main.rs").exists());
}
