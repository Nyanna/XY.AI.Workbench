use tree_sitter::Node;
use crate::syntax::{children, text};
pub(crate) struct Import<'tree, 'src> {
    pub node: Node<'tree>,
    pub path: Vec<&'src str>,
    pub alias: Option<&'src str>,
}
pub(crate) fn path_parts<'a>(node: Node<'_>, source: &'a str) -> Vec<&'a str> {
    match node.kind() {
        "scoped_identifier" | "scoped_type_identifier" => {
            let mut path = node
                .child_by_field_name("path")
                .map_or_else(Vec::new, |base| path_parts(base, source));
            if let Some(name) = node.child_by_field_name("name") {
                path.extend(path_parts(name, source));
            }
            path
        }
        "generic_type" | "generic_type_with_turbofish" => {
            node.child_by_field_name("type")
                .map_or_else(Vec::new, |base| path_parts(base, source))
        }
        "identifier" | "type_identifier" | "crate" | "self" | "super" => {
            vec![text(node, source).trim_start_matches("r#")]
        }
        _ => Vec::new(),
    }
}
fn expand<'tree, 'src>(
    node: Node<'tree>,
    declaration: Node<'tree>,
    prefix: &[&'src str],
    source: &'src str,
    imports: &mut Vec<Import<'tree, 'src>>,
) {
    let mut path = prefix.to_vec();
    let alias = match node.kind() {
        "scoped_use_list" => {
            if let Some(base) = node.child_by_field_name("path") {
                path.extend(path_parts(base, source));
            }
            if let Some(list) = node.child_by_field_name("list") {
                expand(list, declaration, &path, source, imports);
            }
            return;
        }
        "use_list" => {
            for entry in children(node) {
                expand(entry, declaration, &path, source, imports);
            }
            return;
        }
        "use_as_clause" => {
            if let Some(base) = node.child_by_field_name("path") {
                path.extend(path_parts(base, source));
            }
            node.child_by_field_name("alias")
                .map(|alias| text(alias, source).trim_start_matches("r#"))
        }
        "use_wildcard" => {
            for base in children(node) {
                path.extend(path_parts(base, source));
            }
            path.push("*");
            None
        }
        _ => {
            let parts = path_parts(node, source);
            if parts.is_empty() {
                return;
            }
            path.extend(parts);
            None
        }
    };
    if !path.is_empty() {
        imports
            .push(Import {
                node: declaration,
                path,
                alias,
            });
    }
}
pub(crate) fn imports<'tree, 'src>(
    node: Node<'tree>,
    source: &'src str,
) -> Vec<Import<'tree, 'src>> {
    let mut result = Vec::new();
    if let Some(argument) = node.child_by_field_name("argument") {
        expand(argument, node, &[], source, &mut result);
    }
    result
}
