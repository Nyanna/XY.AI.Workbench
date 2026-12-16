use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use crate::ir::{conjoin, Object, ObjectKind};
use crate::parser::gates::cfg_predicates;
use crate::parser::variants::{VariantImports, Variants};
use syn::spanned::Spanned;
use syn::{Attribute, ImplItem, Item, ItemImpl, Type};
use crate::parser::dependencies::{header_names, item_names, member_names};
use crate::parser::source::{item_text, span_text, text_before};
use crate::ir::ObjectKind::{Function, TypeAlias};
use syn::Item::Mod;
use syn::Type::{Path as TypePath, Reference};
#[derive(Debug)]
pub struct Located {
    pub object: Object,
    pub file: PathBuf,
    pub gate: Option<String>,
}
#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    pub owner: String,
    pub ident: String,
    pub target: Option<String>,
    pub inherent: bool,
}
#[derive(Debug, Default)]
pub struct Collected {
    pub objects: Vec<Located>,
    pub members: Vec<Member>,
    pub impl_nodes: BTreeSet<String>,
    pub modules: BTreeSet<String>,
    pub file_gates: BTreeMap<PathBuf, Vec<String>>,
    pub(super) variants: Variants,
}
struct Scope {
    gates: Vec<String>,
}
pub fn collect_items(file: &Path, source: &str, items: &[Item], out: &mut Collected) {
    let gates = out.file_gates.get(file).cloned().unwrap_or_default();
    let scope = Scope { gates };
    collect_scoped(file, source, items, &scope, out);
}
fn collect_scoped(
    file: &Path,
    source: &str,
    items: &[Item],
    scope: &Scope,
    out: &mut Collected,
) {
    let imports = out.variants.imports(items);
    for item in items {
        let attrs = attributes(item);
        let mut gates = scope.gates.clone();
        gates.extend(cfg_predicates(attrs));
        match item {
            Mod(module) => {
                out.modules.insert(module.ident.to_string());
                if let Some((_, inner)) = &module.content {
                    let inner_scope = Scope { gates };
                    collect_scoped(file, source, inner, &inner_scope, out);
                }
            }
            Item::Impl(block) => collect_impl(file, source, block, &gates, &imports, out),
            other => {
                if let Some((name, kind)) = describe(other) {
                    let mut names = imports.dependencies(item_names(other));
                    names.remove(&name);
                    out.objects
                        .push(Located {
                            object: Object {
                                name,
                                kind,
                                body: item_text(source, other),
                                dependencies: names.into_iter().collect(),
                            },
                            file: file.to_path_buf(),
                            gate: conjoin(gates.iter().map(String::as_str)),
                        });
                }
            }
        }
    }
}
pub fn describe(item: &Item) -> Option<(String, ObjectKind)> {
    let (ident, kind) = match item {
        Item::Struct(i) => (&i.ident, ObjectKind::Struct),
        Item::Enum(i) => (&i.ident, ObjectKind::Enum),
        Item::Union(i) => (&i.ident, ObjectKind::Union),
        Item::Trait(i) => (&i.ident, ObjectKind::Trait),
        Item::Type(i) => (&i.ident, TypeAlias),
        Item::Fn(i) => (&i.sig.ident, Function),
        Item::Const(i) => (&i.ident, ObjectKind::Const),
        Item::Static(i) => (&i.ident, ObjectKind::Static),
        Item::Macro(i) => (i.ident.as_ref()?, ObjectKind::Macro),
        _ => return None,
    };
    let name = ident.to_string();
    (name != "_").then_some((name, kind))
}
fn attributes(item: &Item) -> &[Attribute] {
    match item {
        Item::Struct(i) => &i.attrs,
        Item::Enum(i) => &i.attrs,
        Item::Union(i) => &i.attrs,
        Item::Trait(i) => &i.attrs,
        Item::Type(i) => &i.attrs,
        Item::Fn(i) => &i.attrs,
        Item::Const(i) => &i.attrs,
        Item::Static(i) => &i.attrs,
        Item::Macro(i) => &i.attrs,
        Mod(i) => &i.attrs,
        Item::Impl(i) => &i.attrs,
        _ => &[],
    }
}
fn impl_target(block: &ItemImpl) -> Option<String> {
    let name = type_name(&block.self_ty)?;
    let generic = block.generics.type_params().any(|param| param.ident == name);
    (!generic).then_some(name)
}
fn collect_impl(
    file: &Path,
    source: &str,
    block: &ItemImpl,
    gates: &[String],
    imports: &VariantImports,
    out: &mut Collected,
) {
    let head = text_before(source, block.span(), block.brace_token.span.open());
    let head = head.trim_end();
    let owner = impl_name(source, block);
    if out.impl_nodes.insert(owner.clone()) {
        out.objects
            .push(Located {
                object: Object {
                    name: owner.clone(),
                    kind: ObjectKind::Impl,
                    body: format!("{head} {{}}"),
                    dependencies: imports
                        .dependencies(header_names(block))
                        .into_iter()
                        .collect(),
                },
                file: file.to_path_buf(),
                gate: conjoin(gates.iter().map(String::as_str)),
            });
    }
    let target = impl_target(block);
    let opening = format!("{head} {{\n");
    for (index, item) in block.items.iter().enumerate() {
        let (ident, kind) = describe_member(item, index);
        let name = format!("{owner}::{ident}");
        let mut names = imports.dependencies(member_names(item));
        names.remove(&ident);
        names.insert(owner.clone());
        let mut member_gates = gates.to_vec();
        member_gates.extend(cfg_predicates(member_attributes(item)));
        let text = span_text(source, item.span());
        let gate = conjoin(member_gates.iter().map(String::as_str));
        let alternative = out
            .objects
            .iter_mut()
            .find(|located| {
                located.object.name == name && located.file == file
                    && located.object.body.starts_with(&opening)
            });
        if let Some(existing) = alternative {
            existing.object.body = append_item(&existing.object.body, &text);
            let mut merged: BTreeSet<String> = existing
                .object
                .dependencies
                .drain(..)
                .collect();
            merged.extend(names);
            existing.object.dependencies = merged.into_iter().collect();
            existing.gate = either_gate(existing.gate.take(), gate);
            continue;
        }
        out.objects
            .push(Located {
                object: Object {
                    name: name.clone(),
                    kind,
                    body: format!("{opening}    {text}\n}}"),
                    dependencies: names.into_iter().collect(),
                },
                file: file.to_path_buf(),
                gate,
            });
        out.members
            .push(Member {
                name,
                owner: owner.clone(),
                ident,
                target: target.clone(),
                inherent: block.trait_.is_none(),
            });
    }
}
fn append_item(body: &str, item: &str) -> String {
    let open = body.strip_suffix("\n}").unwrap_or(body);
    format!("{open}\n\n    {item}\n}}")
}
fn either_gate(first: Option<String>, second: Option<String>) -> Option<String> {
    match (first, second) {
        (Some(a), Some(b)) if a == b => Some(a),
        (Some(a), Some(b)) => Some(format!("any({a}, {b})")),
        _ => None,
    }
}
fn impl_name(source: &str, block: &ItemImpl) -> String {
    let target = squash(&span_text(source, block.self_ty.span()));
    match &block.trait_ {
        Some((_, path, _)) => {
            format!("impl {} for {target}", squash(& span_text(source, path.span())))
        }
        None => format!("impl {target}"),
    }
}
fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn describe_member(item: &ImplItem, index: usize) -> (String, ObjectKind) {
    match item {
        ImplItem::Fn(i) => (i.sig.ident.to_string(), Function),
        ImplItem::Const(i) => (i.ident.to_string(), ObjectKind::Const),
        ImplItem::Type(i) => (i.ident.to_string(), TypeAlias),
        ImplItem::Macro(i) => {
            let path = i.mac.path.segments.last().map(|s| s.ident.to_string());
            (format!("{}!{index}", path.unwrap_or_default()), Function)
        }
        _ => (format!("item{index}"), Function),
    }
}
fn member_attributes(item: &ImplItem) -> &[Attribute] {
    match item {
        ImplItem::Fn(i) => &i.attrs,
        ImplItem::Const(i) => &i.attrs,
        ImplItem::Type(i) => &i.attrs,
        ImplItem::Macro(i) => &i.attrs,
        _ => &[],
    }
}
fn type_name(ty: &Type) -> Option<String> {
    match ty {
        TypePath(path) => path.path.segments.last().map(|s| s.ident.to_string()),
        Reference(reference) => type_name(&reference.elem),
        _ => None,
    }
}
#[cfg(test)]
#[path = "test/collect.rs"]
mod tests;
