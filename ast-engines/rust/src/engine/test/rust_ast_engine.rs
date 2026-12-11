use super::{empty_file, parse_inner_attrs_and_items, replace};
use crate::engine::addressable_node::AddressableNode;
use crate::engine::node_path::{NodePath, Owner};

#[test]
fn parses_doc_comments_only() {
    let code = "//! line one\n//! line two\n";
    let (attrs, items) = parse_inner_attrs_and_items(code).expect("should parse");
    assert_eq!(attrs.len(), 2);
    assert_eq!(items.len(), 0);
}

#[test]
fn splits_trailing_code_into_items_without_hanging() {
    let code = "//! module doc\nuse tracing::Span;\npub fn x() {}\n";
    let (attrs, items) = parse_inner_attrs_and_items(code).expect("should parse");
    assert_eq!(attrs.len(), 1);
    assert_eq!(items.len(), 2);
}

#[test]
fn replace_module_doc_with_mixed_doc_and_items() {
    let mut file = empty_file();
    let node = AddressableNode {
        id: "ModuleDoc".to_string(),
        path: NodePath::range(Vec::new(), Owner::FileAttrs, None, 0, 0),
        node_type: "Attrs".to_string(),
        name: None,
        lineno: 1,
        end_lineno: 1,
        parent_type: "File".to_string(),
        expandable: false,
        is_definition: true,
    };
    let code = "//! Tracing conventions and init.\n//!\n//! Second line.\n\nuse tracing::Span;\n\npub const FIELD_TASK_ID: &str = \"task_id\";\n\npub fn init_tracing() {}\n";
    replace(&mut file, &node, code).expect("replace should succeed, not hang or error");
    assert_eq!(file.attrs.len(), 3, "each //! line is its own attr in file.attrs");
    assert_eq!(file.items.len(), 3, "use + const + fn go to file.items");
}
