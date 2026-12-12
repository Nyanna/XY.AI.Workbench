use super::*;
use crate::ir::Object;
fn linked(entries: &[(&str, ObjectKind, &str, &[&str])]) -> ObjectTable {
    let mut table = ObjectTable::new();
    for (name, kind, body, deps) in entries {
        table
            .insert(Object {
                name: name.to_string(),
                kind: *kind,
                body: body.to_string(),
                dependencies: deps.iter().map(|dep| dep.to_string()).collect(),
            });
    }
    table
}
fn table(entries: &[(&str, ObjectKind)]) -> ObjectTable {
    let mut table = ObjectTable::new();
    for (name, kind) in entries {
        table
            .insert(Object {
                name: name.to_string(),
                kind: *kind,
                body: String::new(),
                dependencies: Vec::new(),
            });
    }
    table
}
fn layout_of(table: &ObjectTable) -> Layout {
    Layout::new(table, &BTreeMap::new())
}
fn child_names(layout: &Layout, dir: &str) -> Vec<String> {
    layout.children(dir).iter().map(|child| child.name.clone()).collect()
}
#[test]
fn snake_case_handles_words_acronyms_and_constants() {
    assert_eq!(snake_case("ObjectTable"), "object_table");
    assert_eq!(snake_case("HTTPServer"), "http_server");
    assert_eq!(snake_case("CONFLICTS_FILE"), "conflicts_file");
    assert_eq!(snake_case("parse_args"), "parse_args");
    assert_eq!(snake_case("Utf8Text"), "utf8_text");
}
#[test]
fn names_starting_with_a_digit_get_a_prefix() {
    assert_eq!(snake_case("9lives"), "_9lives");
}
#[test]
fn objects_without_dependencies_share_the_lowest_layer() {
    let layout = layout_of(
        &table(&[("Error", ObjectKind::Enum), ("run", ObjectKind::Function)]),
    );
    assert_eq!(layout.module("Error"), Some("a::error"));
    assert_eq!(layout.module("run"), Some("a::run"));
    assert_eq!(layout.module("absent"), None);
    assert_eq!(child_names(& layout, ""), vec!["a"]);
    assert_eq!(child_names(& layout, "a"), vec!["error", "run"]);
}
#[test]
fn users_sit_in_higher_layers_than_their_shared_dependencies() {
    let layout = layout_of(
        &linked(
            &[
                ("A", ObjectKind::Struct, "", &["Shared"]),
                ("B", ObjectKind::Struct, "", &["Shared"]),
                ("Shared", ObjectKind::Struct, "", &[]),
            ],
        ),
    );
    assert_eq!(layout.module("Shared"), Some("a::shared"));
    assert_eq!(layout.module("A"), Some("b::a_"));
    assert_eq!(layout.module("B"), Some("b::b_"));
    assert_eq!(child_names(& layout, ""), vec!["a", "b"]);
}
#[test]
fn exclusive_dependencies_move_into_a_directory_of_their_owner() {
    let layout = layout_of(
        &linked(
            &[
                ("Alpha", ObjectKind::Struct, "", &["Beta"]),
                ("Beta", ObjectKind::Struct, "", &[]),
            ],
        ),
    );
    assert_eq!(layout.module("Alpha"), Some("a::alpha::alpha"));
    assert_eq!(layout.module("Beta"), Some("a::alpha::a::beta"));
    assert_eq!(child_names(& layout, "a"), vec!["alpha"]);
    assert_eq!(child_names(& layout, "a::alpha"), vec!["a", "alpha"]);
    assert_eq!(child_names(& layout, "a::alpha::a"), vec!["beta"]);
    assert!(layout.children("a::alpha::a::beta").is_empty());
}
#[test]
fn leaf_children_carry_their_object_and_directories_do_not() {
    let layout = layout_of(
        &linked(
            &[
                ("Alpha", ObjectKind::Struct, "", &["Beta"]),
                ("Beta", ObjectKind::Struct, "", &[]),
            ],
        ),
    );
    let inner = layout.children("a::alpha");
    assert_eq!(inner[0].object, None);
    assert_eq!(inner[1].object.as_deref(), Some("Alpha"));
}
#[test]
fn mutually_dependent_objects_share_a_directory() {
    let layout = layout_of(
        &linked(
            &[
                ("Ping", ObjectKind::Struct, "", &["Pong"]),
                ("Pong", ObjectKind::Struct, "", &["Ping"]),
                ("User", ObjectKind::Function, "", &["Ping"]),
            ],
        ),
    );
    assert_eq!(layout.module("User"), Some("a::user::user"));
    assert_eq!(layout.module("Ping"), Some("a::user::a::ping"));
    assert_eq!(layout.module("Pong"), Some("a::user::a::pong"));
}
#[test]
fn more_than_26_layers_use_two_letter_names() {
    let names: Vec<String> = (0..28).map(|number| format!("n{number:02}")).collect();
    let mut table = ObjectTable::new();
    for (position, name) in names.iter().enumerate() {
        let deps = if position == 0 {
            vec![]
        } else {
            vec![names[position - 1].clone()]
        };
        table
            .insert(Object {
                name: name.clone(),
                kind: ObjectKind::Const,
                body: String::new(),
                dependencies: deps,
            });
    }
    table
        .insert(Object {
            name: "hub".into(),
            kind: ObjectKind::Function,
            body: String::new(),
            dependencies: names.clone(),
        });
    let layout = layout_of(&table);
    assert_eq!(layout.module("n00"), Some("a::hub::aa::n00"));
    assert_eq!(layout.module("n27"), Some("a::hub::bb::n27"));
    assert_eq!(layout.children("a::hub").len(), 29);
}
#[test]
fn colliding_module_names_are_made_unique_by_kind() {
    let layout = layout_of(
        &table(
            &[
                ("FOO", ObjectKind::Const),
                ("Foo", ObjectKind::Struct),
                ("foo", ObjectKind::Function),
            ],
        ),
    );
    assert_eq!(layout.module("FOO"), Some("a::foo"));
    assert_eq!(layout.module("Foo"), Some("a::foo_struct"));
    assert_eq!(layout.module("foo"), Some("a::foo_fn"));
}
#[test]
fn objects_with_symbols_in_their_names_get_plain_module_names() {
    let layout = layout_of(
        &table(
            &[
                ("impl Foo<A>::new", ObjectKind::Function),
                ("impl fmt::Display for Foo", ObjectKind::Impl),
            ],
        ),
    );
    assert_eq!(layout.module("impl Foo<A>::new"), Some("a::impl_foo_new"));
    assert_eq!(
        layout.module("impl fmt::Display for Foo"), Some("a::impl_fmt_display_for_foo")
    );
}
#[test]
fn generic_arguments_stay_in_the_module_name_only_when_they_separate_objects() {
    let layout = layout_of(
        &table(
            &[
                ("impl Foo<u8>::new", ObjectKind::Function),
                ("impl Foo<u16>::new", ObjectKind::Function),
                ("impl Bar<A, B, C>::run", ObjectKind::Function),
                ("impl Baz<Box<dyn Fn() -> X>>::go", ObjectKind::Function),
            ],
        ),
    );
    assert_eq!(layout.module("impl Foo<u8>::new"), Some("a::impl_foo_u8_new"));
    assert_eq!(layout.module("impl Foo<u16>::new"), Some("a::impl_foo_u16_new"));
    assert_eq!(layout.module("impl Bar<A, B, C>::run"), Some("a::impl_bar_run"));
    assert_eq!(
        layout.module("impl Baz<Box<dyn Fn() -> X>>::go"), Some("a::impl_baz_go")
    );
}
#[test]
fn long_symbolic_names_are_shortened() {
    let long = format!("impl Foo<{}>", "Segment".repeat(40));
    let layout = layout_of(&table(&[(long.as_str(), ObjectKind::Impl)]));
    let module = layout.module(&long).unwrap();
    assert!(module.len() <= "a::".len() + 80, "{module}");
}
#[test]
fn reserved_names_are_not_used_as_modules() {
    let layout = layout_of(
        &table(
            &[
                ("main", ObjectKind::Function),
                ("type", ObjectKind::Function),
                ("Std", ObjectKind::Struct),
                ("test", ObjectKind::Function),
            ],
        ),
    );
    assert_eq!(layout.module("main"), Some("a::main_"));
    assert_eq!(layout.module("type"), Some("a::type_"));
    assert_eq!(layout.module("Std"), Some("a::std_"));
    assert_eq!(layout.module("test"), Some("a::test_"));
}
#[test]
fn names_that_look_like_layers_are_not_used_as_modules() {
    let layout = layout_of(
        &table(
            &[
                ("a", ObjectKind::Function),
                ("zz", ObjectKind::Function),
                ("abc", ObjectKind::Function),
            ],
        ),
    );
    assert_eq!(layout.module("a"), Some("a::a_"));
    assert_eq!(layout.module("zz"), Some("a::zz_"));
    assert_eq!(layout.module("abc"), Some("a::abc"));
    assert!(is_layer_name("ab") && ! is_layer_name("abc") && ! is_layer_name("a1"));
}
#[test]
fn macros_are_not_rewritable() {
    let layout = layout_of(
        &table(&[("m", ObjectKind::Macro), ("f", ObjectKind::Function)]),
    );
    assert!(layout.is_macro("m"));
    assert_eq!(layout.rewritable("m"), None);
    assert_eq!(layout.rewritable("f"), Some("a::f_"));
}
#[test]
fn a_type_export_takes_precedence_over_a_root_layer_name() {
    let table = table(&[("Foo", ObjectKind::Struct)]);
    let exports = [
        RootExport {
            name: "a".into(),
            target: "Foo".into(),
            gate: None,
        },
    ];
    let layout = Layout::with_exports(&table, &BTreeMap::new(), &exports);
    assert_eq!(layout.children("") [0].name, "b");
    assert_eq!(layout.module("Foo"), Some("b::foo"));
}
#[test]
fn shared_modules_resolve_to_the_module_of_their_host() {
    let mut layout = layout_of(&table(&[("run", ObjectKind::Function)]));
    layout.share_module("limit", "run");
    layout.share_module("other", "absent");
    assert_eq!(layout.module("limit"), layout.module("run"));
    assert_eq!(layout.rewritable("limit"), Some("a::run"));
    assert_eq!(layout.module("other"), None);
}
#[test]
fn hosted_tests_get_their_own_module_below_their_host() {
    let table = linked(
        &[
            ("parse", ObjectKind::Function, "fn parse() {}", &[]),
            ("parses", ObjectKind::Function, "#[test]\nfn parses() {}", &["parse"]),
        ],
    );
    let layout = layout_of(&table);
    let host = layout.module("parse").unwrap();
    assert_eq!(
        layout.module("parses"), Some(format!("{host}::tests::parses") .as_str())
    );
    assert_eq!(layout.tests_in(host), ["parses".to_string()]);
    assert!(layout.is_hosted("parses"));
    assert!(layout.tests_in("a::other").is_empty());
}
#[test]
fn tests_with_unrelated_dependencies_still_live_below_a_host() {
    let table = linked(
        &[
            ("A", ObjectKind::Struct, "struct A;", &[]),
            ("B", ObjectKind::Struct, "struct B;", &[]),
            ("t", ObjectKind::Function, "#[test]\nfn t() {}", &["A", "B"]),
        ],
    );
    let layout = layout_of(&table);
    let hosted = ["A", "B"]
        .iter()
        .filter(|name| !layout.tests_in(layout.module(name).unwrap()).is_empty())
        .count();
    assert_eq!(hosted, 1);
    assert!(layout.module("t").unwrap().contains("::tests::"));
}
#[test]
fn tests_of_one_host_get_distinct_modules() {
    let table = linked(
        &[
            ("parse", ObjectKind::Function, "fn parse() {}", &[]),
            ("one", ObjectKind::Function, "#[test]\nfn one() {}", &["parse"]),
            ("two", ObjectKind::Function, "#[test]\nfn two() {}", &["parse"]),
        ],
    );
    let layout = layout_of(&table);
    assert_ne!(layout.module("one"), layout.module("two"));
    assert_eq!(layout.tests_in(layout.module("parse").unwrap()).len(), 2);
}
#[test]
fn macros_never_host_tests() {
    let table = linked(
        &[
            ("shout", ObjectKind::Macro, "macro_rules! shout {}", &[]),
            ("run", ObjectKind::Function, "fn run() {}", &[]),
            ("t", ObjectKind::Function, "#[test]\nfn t() {}", &["shout", "run"]),
        ],
    );
    let layout = layout_of(&table);
    assert_eq!(layout.tests_in(layout.module("run").unwrap()), ["t".to_string()]);
    assert!(layout.tests_in(layout.module("shout").unwrap()).is_empty());
}
#[test]
fn gates_mark_objects_as_tests() {
    let table = linked(
        &[
            ("parse", ObjectKind::Function, "fn parse() {}", &[]),
            ("parses", ObjectKind::Function, "fn parses() {}", &["parse"]),
        ],
    );
    let gates = BTreeMap::from([("parses".to_string(), "test".to_string())]);
    let layout = Layout::new(&table, &gates);
    assert!(layout.is_hosted("parses"));
    assert_eq!(layout.tests_in(layout.module("parse").unwrap()).len(), 1);
}
