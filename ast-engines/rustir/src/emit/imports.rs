use std::collections::BTreeSet;
use crate::emit::layout::Layout;
use crate::ir::{without_test, Object, Project};
use crate::ir::ObjectKind::Impl;
pub fn gate_attribute(gate: Option<&str>) -> String {
    gate.map_or_else(String::new, |predicate| format!("#[cfg({predicate})]\n"))
}
pub fn test_gate_attribute(gate: Option<&str>) -> String {
    gate_attribute(gate.and_then(without_test).as_deref())
}
pub fn local_name(path: &str) -> Option<&str> {
    if let Some((_, alias)) = path.rsplit_once(" as ") {
        return (alias != "_").then_some(alias);
    }
    path.rsplit("::").next().filter(|last| *last != "*")
}
fn mentions(body: &str, name: &str) -> bool {
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    body.match_indices(name)
        .any(|(start, found)| {
            let before = body[..start].chars().next_back();
            let after = body[start + found.len()..].chars().next();
            !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
        })
}
fn is_member(project: &Project, name: &str) -> bool {
    project.members.contains_key(name)
        || project.objects.get(name).is_some_and(|object| object.kind == Impl)
}
pub fn use_block<'a>(
    project: &Project,
    layout: &Layout,
    object: &'a Object,
) -> (String, BTreeSet<&'a str>) {
    let (lines, external_bindings) = use_lines(project, layout, object);
    if lines.is_empty() {
        return (String::new(), external_bindings);
    }
    (format!("{}\n\n", lines.join("\n")), external_bindings)
}
fn use_lines<'a>(
    project: &Project,
    layout: &Layout,
    object: &'a Object,
) -> (Vec<String>, BTreeSet<&'a str>) {
    let hosted = layout.is_hosted(&object.name);
    let dependency_gate = |name: &str| {
        let gate = project.gates.get(name).map(String::as_str);
        if hosted { test_gate_attribute(gate) } else { gate_attribute(gate) }
    };
    let internal: BTreeSet<&str> = object
        .dependencies
        .iter()
        .map(String::as_str)
        .filter(|name| *name != object.name && project.objects.contains(name))
        .filter(|name| !layout.is_macro(name) && !is_member(project, name))
        .collect();
    let variants: Vec<_> = object
        .dependencies
        .iter()
        .filter_map(|path| { project.objects.variant_import(path) })
        .collect();
    let indirect_only = |name: &str| {
        let aliased = project
            .aliases
            .get(&object.name)
            .is_some_and(|aliases| aliases.values().any(|target| target == name));
        (aliased || variants.iter().any(|(parent, _)| *parent == name))
            && !mentions(&object.body, name)
    };
    let mut lines: Vec<String> = internal
        .iter()
        .filter(|name| !indirect_only(name))
        .filter_map(|name| {
            layout
                .module(name)
                .map(|module| {
                    let gate = dependency_gate(name);
                    format!("{gate}use crate::{module}::{name};")
                })
        })
        .collect();
    let aliased: BTreeSet<String> = project
        .aliases
        .get(&object.name)
        .into_iter()
        .flatten()
        .filter(|(alias, _)| !internal.contains(alias.as_str()))
        .filter(|(_, target)| !layout.is_macro(target))
        .filter_map(|(alias, target)| {
            let module = layout.module(target)?;
            let gate = dependency_gate(target);
            Some(format!("{gate}use crate::{module}::{target} as {alias};"))
        })
        .collect();
    lines.extend(aliased);
    let external: BTreeSet<_> = object
        .dependencies
        .iter()
        .filter(|path| path.contains("::") && !path.starts_with("crate::"))
        .filter(|path| !project.objects.contains(path))
        .filter(|path| {
            local_name(path)
                .map_or(true, |local| local != object.name && !internal.contains(local))
        })
        .map(|path| (format!("use {path};"), local_name(path)))
        .collect();
    let mut external_bindings = BTreeSet::new();
    for (parent, variant) in variants {
        if let Some(module) = layout.module(parent) {
            let gate = dependency_gate(parent);
            lines.push(format!("{gate}use crate::{module}::{parent}::{variant};"));
            external_bindings.extend(local_name(variant));
        }
    }
    for (line, binding) in external {
        lines.push(line);
        external_bindings.extend(binding);
    }
    (lines, external_bindings)
}
#[cfg(test)]
#[path = "test/imports.rs"]
mod tests;
