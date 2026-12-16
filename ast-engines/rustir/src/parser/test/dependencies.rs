use super::*;
use syn::parse_file;
use syn::Item::Impl;
fn names_of(source: &str) -> Vec<String> {
    let file = parse_file(source).unwrap();
    item_names(&file.items[0]).names.into_iter().collect()
}
#[test]
fn collects_field_types() {
    let names = names_of("struct S { a: Alpha, b: Vec<Beta> }");
    assert!(names.contains(& "Alpha".to_string()));
    assert!(names.contains(& "Beta".to_string()));
}
#[test]
fn collects_calls_and_signature_types() {
    let names = names_of("fn f(x: In) -> Out { helper(x) }");
    for expected in ["In", "Out", "helper"] {
        assert!(names.contains(& expected.to_string()), "missing {expected}");
    }
}
#[test]
fn module_segments_are_not_dependencies() {
    let names = names_of("fn f() { crate::m::helper(); }");
    assert!(! names.contains(& "m".to_string()));
    assert!(! names.contains(& "crate".to_string()));
    assert!(names.contains(& "helper".to_string()));
}
#[test]
fn type_segment_counts_but_associated_item_name_does_not_replace_it() {
    let names = names_of("fn f() { m::Kind::build(); }");
    assert!(names.contains(& "Kind".to_string()));
    assert!(! names.contains(& "m".to_string()));
}
#[test]
fn collects_identifiers_inside_macro_tokens() {
    let names = names_of("fn f() { println!(\"{}\", compute(Value)); }");
    assert!(names.contains(& "compute".to_string()));
    assert!(names.contains(& "Value".to_string()));
}
#[test]
fn collects_inline_format_arguments() {
    let names = names_of(
        "fn f() { println!(\"{LIMIT} and {other:?} but {{ESCAPED}} {0}\"); }",
    );
    assert!(names.contains(& "LIMIT".to_string()));
    assert!(names.contains(& "other".to_string()));
    assert!(! names.contains(& "ESCAPED".to_string()));
}
#[test]
fn collects_trait_and_target_of_impl() {
    let names = names_of("impl Contract for Target {}");
    assert!(names.contains(& "Contract".to_string()));
    assert!(names.contains(& "Target".to_string()));
}
#[test]
fn does_not_collect_the_defined_name_or_local_bindings() {
    let names = names_of("fn defined() { let local = 1; }");
    assert!(! names.contains(& "local".to_string()));
    assert!(! names.contains(& "defined".to_string()));
}
#[test]
fn header_names_cover_generics_target_and_trait_but_not_members() {
    let file = parse_file(
            "impl<T: Bound> Contract for Target<T> { fn m() -> Hidden { todo!() } }",
        )
        .unwrap();
    let Impl(block) = &file.items[0] else {
        panic!("expected an impl block");
    };
    let names = header_names(block).names;
    for expected in ["Bound", "Contract", "Target"] {
        assert!(names.contains(expected), "{names:?}");
    }
    assert!(! names.contains("Hidden"), "{names:?}");
}
#[test]
fn member_names_cover_the_signature_and_the_body() {
    let file = parse_file("impl S { fn m(&self, _: In) -> Out { Helper::make() } }")
        .unwrap();
    let Impl(block) = &file.items[0] else {
        panic!("expected an impl block");
    };
    let names = member_names(&block.items[0]).names;
    for expected in ["In", "Out", "Helper", "make"] {
        assert!(names.contains(expected), "{names:?}");
    }
}
#[test]
fn usage_separates_method_calls_from_path_names() {
    let found = usage("fn f() { Foo::make(); x.run(); }").unwrap();
    assert!(found.names.contains("make") && found.names.contains("Foo"));
    assert!(found.calls.contains("run") && ! found.calls.contains("make"));
}
#[test]
fn usage_of_unparsable_text_is_absent() {
    assert!(usage("fn f( {").is_none());
}
