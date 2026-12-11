use std::collections::BTreeSet;
use std::path::Path;

use tree_sitter::Node;

use crate::config::Config;
use crate::syntax::{ancestors, children, nodes, production_nodes, text};
use crate::Diagnostic;

struct Import<'tree, 'src> {
    node: Node<'tree>,
    path: Vec<&'src str>,
    alias: Option<&'src str>,
}

fn path_parts<'a>(node: Node<'_>, source: &'a str) -> Vec<&'a str> {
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
        "generic_type" | "generic_type_with_turbofish" => node
            .child_by_field_name("type")
            .map_or_else(Vec::new, |base| path_parts(base, source)),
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
        imports.push(Import {
            node: declaration,
            path,
            alias,
        });
    }
}

fn imports<'tree, 'src>(node: Node<'tree>, source: &'src str) -> Vec<Import<'tree, 'src>> {
    let mut result = Vec::new();
    if let Some(argument) = node.child_by_field_name("argument") {
        expand(argument, node, &[], source, &mut result);
    }
    result
}

pub(crate) fn check_aliases(
    config: &Config,
    file: &Path,
    root: Node<'_>,
    source: &str,
    report: &mut Vec<Diagnostic>,
) {
    if !config.no_alias_chains
        && config.forbidden_import_root.is_none()
        && config.forbidden_import_segment.is_none()
    {
        return;
    }
    let imports: Vec<_> = nodes(root)
        .filter(|node| node.kind() == "use_declaration")
        .flat_map(|node| imports(node, source))
        .collect();
    let aliases: BTreeSet<_> = imports
        .iter()
        .filter_map(|entry| entry.alias)
        .filter(|alias| *alias != "_")
        .collect();
    for entry in &imports {
        let first = entry.path[0];
        let message = if config
            .forbidden_import_root
            .as_ref()
            .is_some_and(|pattern| pattern.is_match(first))
        {
            format!("forbidden import root `{first}`")
        } else if config.no_alias_chains
            && entry.path.len() > 1
            && entry.alias.is_some()
            && aliases.contains(first)
        {
            format!("import alias defined through alias `{first}`")
        } else if let Some(segment) = entry.path.iter().skip(1).find(|segment| {
            config
                .forbidden_import_segment
                .as_ref()
                .is_some_and(|pattern| pattern.is_match(segment))
        }) {
            format!("forbidden import path segment `{segment}`")
        } else {
            continue;
        };
        report.push(Diagnostic::at(file, entry.node, "import-alias", message));
    }
}

fn file_module(path: &Path) -> Vec<&str> {
    let mut module: Vec<_> = path
        .parent()
        .into_iter()
        .flat_map(Path::iter)
        .filter_map(|part| part.to_str())
        .collect();
    if let Some(stem) = path.file_stem().and_then(|name| name.to_str()) {
        if stem != "mod" && !(module.is_empty() && matches!(stem, "lib" | "main")) {
            module.push(stem);
        }
    }
    module
}

fn resolve_layer<'a>(path: &[&'a str], module: &[&'a str]) -> Option<&'a str> {
    let (first, rest) = path.split_first()?;
    let mut base = match *first {
        "crate" => Vec::new(),
        "self" => module.to_vec(),
        "super" => module.split_last()?.1.to_vec(),
        _ => return None,
    };
    let mut rest = rest.iter().copied();
    let next = loop {
        match rest.next() {
            Some("super") => {
                base.pop()?;
            }
            next => break next,
        }
    };
    base.first().copied().or(next)
}

pub(crate) fn check_layers(
    config: &Config,
    file: &Path,
    relative: &Path,
    root: Node<'_>,
    source: &str,
    report: &mut Vec<Diagnostic>,
) {
    let Some(layers) = &config.layers else { return };
    if config.is_test_path(relative) || relative.file_name().is_some_and(|name| name == "tests.rs")
    {
        return;
    }
    let rank = |name| layers.ordered.iter().position(|layer| layer == name);
    let file_module = file_module(relative);
    for node in production_nodes(root, source) {
        let paths = match node.kind() {
            "use_declaration" => imports(node, source)
                .into_iter()
                .map(|entry| entry.path)
                .collect(),
            "scoped_identifier" | "scoped_type_identifier"
                if !ancestors(node).any(|parent| parent.kind() == "use_declaration")
                    && !node.parent().is_some_and(|parent| {
                        matches!(
                            parent.kind(),
                            "scoped_identifier" | "scoped_type_identifier"
                        ) && parent.child_by_field_name("path") == Some(node)
                    }) =>
            {
                vec![path_parts(node, source)]
            }
            _ => continue,
        };
        let mut inline: Vec<_> = ancestors(node)
            .filter(|parent| parent.kind() == "mod_item")
            .filter_map(|parent| parent.child_by_field_name("name"))
            .map(|name| text(name, source))
            .collect();
        inline.reverse();
        let module: Vec<_> = file_module.iter().copied().chain(inline).collect();
        let Some(own) = module.first().copied() else {
            continue;
        };
        let Some(own_rank) = rank(own) else { continue };
        for path in paths {
            if let Some(target) = resolve_layer(&path, &module) {
                if rank(target).is_some_and(|target_rank| target_rank > own_rank) {
                    report.push(Diagnostic::at(
                        file,
                        node,
                        "layer-direction",
                        format!(
                            "layer `{own}` depends on higher layer `{target}` via `{}`",
                            path.join("::")
                        ),
                    ));
                }
            }
        }
    }
}
