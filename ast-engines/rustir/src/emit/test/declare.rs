use super::*;

fn item(name: &str, public: bool, macros: bool, gate: Option<&str>) -> Declaration {
    Declaration {
        name: name.into(),
        public,
        macros,
        gate: gate.map(String::from),
    }
}

#[test]
fn declarations_keep_their_order() {
    let text = module_declarations(&[item("b", false, false, None), item("a", false, false, None)]);
    assert_eq!(text, "pub(crate) mod b;\npub(crate) mod a;\n");
}

#[test]
fn public_modules_are_declared_pub() {
    assert_eq!(module_declarations(&[item("api", true, false, None)]), "pub mod api;\n");
}

#[test]
fn macro_modules_are_marked_for_textual_scope() {
    assert_eq!(
        module_declarations(&[item("shout", false, true, None)]),
        "#[macro_use]\npub(crate) mod shout;\n"
    );
}

#[test]
fn gates_precede_the_other_attributes() {
    assert_eq!(
        module_declarations(&[item("shout", true, true, Some("unix"))]),
        "#[cfg(unix)]\n#[macro_use]\npub mod shout;\n"
    );
}

#[test]
fn no_items_declare_nothing() {
    assert_eq!(module_declarations(&[]), "");
}
