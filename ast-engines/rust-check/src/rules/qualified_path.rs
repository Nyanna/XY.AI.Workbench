use tree_sitter::Node;

use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{ancestors, children, is_attribute, text, walk};

pub(crate) struct QualifiedPath;

impl Rule for QualifiedPath {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let source = file.source;
        for node in walk(file.root, inspect) {
            if !importable(node, source) {
                continue;
            }
            if node.parent().is_some_and(|parent| {
                parent.child_by_field_name("path") == Some(node) && importable(parent, source)
            }) {
                continue;
            }
            let path = text(node, source);
            report.push(Diagnostic::at(
                file.path,
                node,
                "qualified-path",
                format!("import `{path}` in the file header and use its imported name"),
            ));
        }
    }
}

fn inspect(node: Node<'_>) -> bool {
    !is_attribute(node)
        && !matches!(
            node.kind(),
            "use_declaration" | "mod_item" | "visibility_modifier" | "token_tree" | "macro_definition"
        )
}

fn importable(node: Node<'_>, source: &str) -> bool {
    if !matches!(node.kind(), "scoped_identifier" | "scoped_type_identifier") {
        return false;
    }
    let Some(qualifier) = node.child_by_field_name("path") else {
        return text(node, source).starts_with("::");
    };
    let Some(name) = node.child_by_field_name("name") else {
        return false;
    };
    let owner = path_name(qualifier);
    let variant = name_text(name, source);
    let base = qualifier.child_by_field_name("path");
    let declaration = owner.and_then(|owner| {
        if base.is_none() {
            find_item(node, name_text(owner, source), source)
        } else if base.is_some_and(|base| base.kind() == "self") {
            let root = ancestors(node).last()?;
            named_item(root, name_text(owner, source), source)
        } else {
            None
        }
    });
    if let Some(item) = declaration {
        if item.parent().is_none_or(|parent| parent.kind() != "source_file") {
            return false;
        }
        if item.kind() == "enum_item" {
            return variant_position(node)
                && item.child_by_field_name("body").is_some_and(|body| {
                    children(body).into_iter().any(|entry| {
                        entry.child_by_field_name("name")
                            .is_some_and(|name| name_text(name, source) == variant)
                    })
                });
        }
    }
    if module_path(qualifier, node, source) {
        return true;
    }
    declaration.is_none()
        && owner.is_some_and(|owner| {
            let owner = name_text(owner, source);
            owner != "Self" && starts_uppercase(owner)
        })
        && base.is_none_or(|base| module_path(base, node, source))
        && variant_position(node)
        && starts_uppercase(variant)
        && variant.chars().any(char::is_lowercase)
}

fn module_path(path: Node<'_>, usage: Node<'_>, source: &str) -> bool {
    let Some(name) = path_name(path) else { return false };
    let name = name_text(name, source);
    if let Some(base) = path.child_by_field_name("path") {
        return !starts_uppercase(name) && module_path(base, usage, source);
    }
    if let Some(item) = find_item(usage, name, source) {
        return item.kind() == "mod_item"
            && item.parent().is_some_and(|parent| parent.kind() == "source_file");
    }
    !starts_uppercase(name)
        && !matches!(name, "bool" | "char" | "str" | "f16" | "f32" | "f64" | "f128"
            | "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
            | "u8" | "u16" | "u32" | "u64" | "u128" | "usize")
}

fn path_name(path: Node<'_>) -> Option<Node<'_>> {
    match path.kind() {
        "scoped_identifier" | "scoped_type_identifier" => path.child_by_field_name("name"),
        "identifier" | "type_identifier" | "crate" | "self" | "super" => Some(path),
        _ => None,
    }
}

fn find_item<'tree>(node: Node<'tree>, name: &str, source: &str) -> Option<Node<'tree>> {
    for scope in ancestors(node) {
        if let Some(parameters) = scope.child_by_field_name("type_parameters") {
            if let Some(parameter) = named_item(parameters, name, source) {
                return Some(parameter);
            }
        }
        if matches!(scope.kind(), "block" | "source_file") {
            if let Some(item) = named_item(scope, name, source) {
                return Some(item);
            }
        }
    }
    None
}

fn named_item<'tree>(scope: Node<'tree>, name: &str, source: &str) -> Option<Node<'tree>> {
    children(scope).into_iter().find(|item| {
        item.child_by_field_name("name").is_some_and(|id| name_text(id, source) == name)
    })
}

fn variant_position(node: Node<'_>) -> bool {
    node.kind() == "scoped_identifier"
        || node.parent().is_some_and(|parent| {
            matches!(parent.kind(), "struct_expression" | "struct_pattern" | "tuple_struct_pattern")
        })
}

fn name_text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    text(node, source).trim_start_matches("r#")
}

fn starts_uppercase(name: &str) -> bool {
    name.trim_start_matches('_').starts_with(char::is_uppercase)
}

#[cfg(test)]
#[path = "test/qualified_path.rs"]
mod tests;
