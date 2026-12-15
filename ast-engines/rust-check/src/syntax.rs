use tree_sitter::Node;
use std::iter::{from_fn, successors};
pub(crate) fn children(node: Node<'_>) -> Vec<Node<'_>> {
    node.named_children(&mut node.walk()).collect()
}
pub(crate) fn text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    &source[node.byte_range()]
}
pub(crate) fn walk<'tree>(
    root: Node<'tree>,
    keep: impl Fn(Node<'tree>) -> bool,
) -> impl Iterator<Item = Node<'tree>> {
    let mut pending = vec![root];
    from_fn(move || {
        while let Some(node) = pending.pop() {
            if keep(node) {
                pending.extend(children(node).into_iter().rev());
                return Some(node);
            }
        }
        None
    })
}
pub(crate) fn nodes(root: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    walk(root, |_| true)
}
pub(crate) fn is_comment(node: Node<'_>) -> bool {
    matches!(node.kind(), "line_comment" | "block_comment")
}
pub(crate) fn is_attribute(node: Node<'_>) -> bool {
    matches!(node.kind(), "attribute_item" | "inner_attribute_item")
}
pub(crate) fn external_module(node: Node<'_>) -> bool {
    node.kind() == "mod_item" && node.child_by_field_name("body").is_none()
}
pub(crate) fn is_test_cfg(node: Node<'_>, source: &str) -> bool {
    if !is_attribute(node) {
        return false;
    }
    let Some(attribute) = children(node)
        .into_iter()
        .find(|child| child.kind() == "attribute") else {
        return false;
    };
    let parts: Vec<_> = children(attribute)
        .into_iter()
        .filter(|child| !is_comment(*child))
        .collect();
    let [name, arguments] = parts.as_slice() else {
        return false;
    };
    if text(*name, source) != "cfg" || arguments.kind() != "token_tree" {
        return false;
    }
    let mut cursor = arguments.walk();
    let tokens: Vec<_> = arguments
        .children(&mut cursor)
        .filter(|child| !is_comment(*child))
        .map(|child| text(child, source))
        .collect();
    matches!(tokens.as_slice(), ["(", "test", ")"] | ["(", "test", ",", ")"])
}
pub(crate) fn is_test_only(node: Node<'_>, source: &str) -> bool {
    let mut previous = node.prev_named_sibling();
    while let Some(sibling) = previous {
        if !is_comment(sibling) && sibling.kind() != "attribute_item" {
            break;
        }
        if is_test_cfg(sibling, source) {
            return true;
        }
        previous = sibling.prev_named_sibling();
    }
    matches!(node.kind(), "source_file" | "declaration_list" | "block")
        && children(node)
            .into_iter()
            .take_while(|child| {
                is_comment(*child) || child.kind() == "inner_attribute_item"
            })
            .any(|child| is_test_cfg(child, source))
}
pub(crate) fn production_nodes<'tree>(
    root: Node<'tree>,
    source: &'tree str,
) -> impl Iterator<Item = Node<'tree>> {
    walk(root, move |node| { !is_attribute(node) && !is_test_only(node, source) })
}
pub(crate) fn ancestors(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    successors(node.parent(), |parent| parent.parent())
}
