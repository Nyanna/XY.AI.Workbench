use std::collections::{HashMap, HashSet};
use tree_sitter::Node;
use crate::diagnostic::Diagnostic;
use crate::imports::{Import, imports, path_parts};
use crate::rule::{Rule, SourceFile};
use crate::syntax::{ancestors, children, is_attribute, text, walk};
pub(crate) struct QualifiedPath;
impl Rule for QualifiedPath {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let source = file.source;
        let header_imports: Vec<_> = children(file.root)
            .into_iter()
            .filter(|node| node.kind() == "use_declaration")
            .flat_map(|node| imports(node, source))
            .collect();
        let candidates: Vec<_> = walk(file.root, inspect)
            .into_iter()
            .filter(|&node| {
                importable(node, source, &header_imports)
                    && !node
                        .parent()
                        .is_some_and(|parent| {
                            parent.child_by_field_name("path") == Some(node)
                                && importable(parent, source, &header_imports)
                        })
            })
            .collect();
        let conflicts = variant_conflicts(&candidates, source, &header_imports);
        for node in candidates {
            let message = match variant_parts(node, source, &header_imports) {
                Some((name, owner)) if conflicts.contains(name) => {
                    let Some(message) = shorten_conflicting_variant(
                        node,
                        name,
                        &owner,
                        source,
                        &header_imports,
                    ) else {
                        continue;
                    };
                    message
                }
                _ => {
                    let path = text(node, source);
                    format!(
                        "import `{path}` in the file header and use its imported name"
                    )
                }
            };
            report.push(Diagnostic::at(file.path, node, "qualified-path", message));
        }
    }
}
fn inspect(node: Node<'_>) -> bool {
    !is_attribute(node)
        && !matches!(
            node.kind(), "use_declaration" | "mod_item" | "visibility_modifier" |
            "token_tree" | "macro_definition"
        )
}
fn importable(node: Node<'_>, source: &str, header_imports: &[Import<'_, '_>]) -> bool {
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
    let declaration = owner
        .and_then(|owner| {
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
                && item
                    .child_by_field_name("body")
                    .is_some_and(|body| {
                        children(body)
                            .into_iter()
                            .any(|entry| {
                                entry
                                    .child_by_field_name("name")
                                    .is_some_and(|name| name_text(name, source) == variant)
                            })
                    });
        }
    }
    if module_path(qualifier, node, source, header_imports) {
        return true;
    }
    declaration.is_none()
        && owner
            .is_some_and(|owner| {
                let owner = name_text(owner, source);
                owner != "Self" && starts_uppercase(owner)
            })
        && !known_type_path(
            &canonical_path(&path_parts(qualifier, source), header_imports),
        ) && base.is_none_or(|base| module_path(base, node, source, header_imports))
        && variant_position(node) && starts_uppercase(variant)
        && variant.chars().any(char::is_lowercase)
}
fn module_path(
    path: Node<'_>,
    usage: Node<'_>,
    source: &str,
    header_imports: &[Import<'_, '_>],
) -> bool {
    let Some(name) = path_name(path) else { return false };
    let name = name_text(name, source);
    if let Some(base) = path.child_by_field_name("path") {
        return !starts_uppercase(name)
            && !known_type_path(
                &canonical_path(&path_parts(path, source), header_imports),
            ) && module_path(base, usage, source, header_imports);
    }
    if let Some(item) = find_item(usage, name, source) {
        return item.kind() == "mod_item"
            && item.parent().is_some_and(|parent| parent.kind() == "source_file");
    }
    !starts_uppercase(name) && !primitive_name(name)
        && !known_type_path(&canonical_path(&[name], header_imports))
}
fn primitive_name(name: &str) -> bool {
    matches!(
        name, "bool" | "char" | "str" | "f16" | "f32" | "f64" | "f128" | "i8" | "i16" |
        "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128" |
        "usize"
    )
}
fn known_type_path(path: &[&str]) -> bool {
    match path {
        ["half", "bf16" | "f16"] => true,
        ["core" | "std", "primitive", name] => primitive_name(name),
        _ => false,
    }
}
fn canonical_path<'src>(
    path: &[&'src str],
    header_imports: &[Import<'_, 'src>],
) -> Vec<&'src str> {
    let Some((&root, suffix)) = path.split_first() else { return Vec::new() };
    if root == "self" {
        return suffix.to_vec();
    }
    let mut matching = header_imports
        .iter()
        .filter_map(|import| {
            let (bound, prefix) = import.path.split_last()?;
            (import.alias.unwrap_or(bound) == root && *bound != "*"
                && !prefix.is_empty())
                .then_some(import.path.as_slice())
        });
    if let Some(import) = matching.next() {
        if matching.all(|other| other == import) {
            let import = import.strip_prefix(&["self"]).unwrap_or(import);
            return import.iter().chain(suffix).copied().collect();
        }
    }
    path.to_vec()
}
fn variant_parts<'src>(
    node: Node<'_>,
    source: &'src str,
    header_imports: &[Import<'_, 'src>],
) -> Option<(&'src str, Vec<&'src str>)> {
    let owner = node.child_by_field_name("path")?;
    if module_path(owner, node, source, header_imports) {
        return None;
    }
    let name = name_text(node.child_by_field_name("name")?, source);
    Some((name, canonical_path(&path_parts(owner, source), header_imports)))
}
fn variant_conflicts<'src>(
    candidates: &[Node<'_>],
    source: &'src str,
    header_imports: &[Import<'_, 'src>],
) -> HashSet<&'src str> {
    let mut owners: HashMap<_, HashSet<_>> = HashMap::new();
    for &node in candidates {
        if let Some((name, owner)) = variant_parts(node, source, header_imports) {
            owners.entry(name).or_default().insert(owner);
        }
    }
    for import in header_imports {
        if let Some((&member, owner)) = import.path.split_last() {
            if starts_uppercase(member)
                && owner.last().is_some_and(|name| starts_uppercase(name))
            {
                if let Some(paths) = owners.get_mut(import.alias.unwrap_or(member)) {
                    paths.insert(canonical_path(owner, header_imports));
                }
            }
        }
    }
    owners
        .into_iter()
        .filter_map(|(name, paths)| (paths.len() > 1).then_some(name))
        .collect()
}
fn shorten_conflicting_variant<'src>(
    node: Node<'_>,
    name: &'src str,
    owner: &[&'src str],
    source: &'src str,
    header_imports: &[Import<'_, 'src>],
) -> Option<String> {
    let path = text(node, source);
    let variant: Vec<_> = owner.iter().copied().chain([name]).collect();
    if let Some(binding) = imported_binding(&variant, node, source, header_imports) {
        return Some(format!("use `{binding}` instead of `{path}`"));
    }
    let qualifier = node.child_by_field_name("path")?;
    let qualified = text(qualifier, source);
    let base = qualifier.child_by_field_name("path");
    if base.is_none() && !qualified.starts_with("::") {
        return None;
    }
    if let Some(binding) = imported_binding(owner, node, source, header_imports) {
        return Some(format!("use `{binding}::{name}` instead of `{path}`"));
    }
    let short = name_text(path_name(qualifier)?, source);
    if let Some(item) = find_item(node, short, source) {
        return (base.is_some_and(|base| base.kind() == "self")
            && item.parent().is_some_and(|parent| parent.kind() == "source_file"))
            .then(|| format!("use `{short}::{name}` instead of `{path}`"));
    }
    if header_imports.iter().filter_map(binding_name).any(|binding| binding == short) {
        return None;
    }
    Some(format!("import `{qualified}` in the file header and use `{short}::{name}`"))
}
fn binding_name<'src>(import: &Import<'_, 'src>) -> Option<&'src str> {
    let name = import.alias.or_else(|| import.path.last().copied())?;
    (!matches!(name, "*" | "_")).then_some(name)
}
fn imported_binding<'src>(
    path: &[&'src str],
    usage: Node<'_>,
    source: &str,
    header_imports: &[Import<'_, 'src>],
) -> Option<&'src str> {
    header_imports
        .iter()
        .filter(|import| canonical_path(&import.path, header_imports) == path)
        .filter_map(binding_name)
        .filter(|binding| find_item(usage, binding, source).is_none())
        .min_by_key(|binding| (binding.len(), *binding))
}
fn path_name(path: Node<'_>) -> Option<Node<'_>> {
    match path.kind() {
        "scoped_identifier" | "scoped_type_identifier" => {
            path.child_by_field_name("name")
        }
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
fn named_item<'tree>(
    scope: Node<'tree>,
    name: &str,
    source: &str,
) -> Option<Node<'tree>> {
    children(scope)
        .into_iter()
        .find(|item| {
            item.child_by_field_name("name")
                .is_some_and(|id| name_text(id, source) == name)
        })
}
fn variant_position(node: Node<'_>) -> bool {
    node.kind() == "scoped_identifier"
        || node
            .parent()
            .is_some_and(|parent| {
                matches!(
                    parent.kind(), "struct_expression" | "struct_pattern" |
                    "tuple_struct_pattern"
                )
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
