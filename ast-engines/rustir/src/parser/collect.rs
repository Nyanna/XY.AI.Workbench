use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use syn::{Attribute, Item, ItemImpl, Type, UseTree};
use crate::ir::{Object, ObjectKind};
use crate::parser::dependencies::item_names;
use crate::parser::source::item_text;
#[derive(Debug)]
pub struct Located {
    pub object: Object,
    pub file: PathBuf,
    pub gate: Option<String>,
}
#[derive(Debug)]
pub struct ImplBlock {
    pub self_name: Option<String>,
    pub trait_name: Option<String>,
    pub names: Vec<String>,
    pub body: String,
}
#[derive(Debug, Default)]
pub struct Collected {
    pub objects: Vec<Located>,
    pub impls: Vec<ImplBlock>,
    pub modules: BTreeSet<String>,
    pub renames: Vec<(String, String)>,
}
struct Scope {
    gates: Vec<String>,
}
pub fn collect_items(file: &Path, source: &str, items: &[Item], out: &mut Collected) {
    let scope = Scope { gates: Vec::new() };
    collect_scoped(file, source, items, &scope, out);
}
fn collect_scoped(
    file: &Path,
    source: &str,
    items: &[Item],
    scope: &Scope,
    out: &mut Collected,
) {
    for item in items {
        let attrs = attributes(item);
        let mut gates = scope.gates.clone();
        gates.extend(cfg_predicates(attrs));
        match item {
            Item::Mod(module) => {
                out.modules.insert(module.ident.to_string());
                if let Some((_, inner)) = &module.content {
                    let inner_scope = Scope { gates };
                    collect_scoped(file, source, inner, &inner_scope, out);
                }
            }
            Item::Use(declaration) => {
                collect_renames(&declaration.tree, &mut out.renames)
            }
            Item::Impl(block) => {
                out.impls
                    .push(ImplBlock {
                        self_name: impl_target(block),
                        trait_name: impl_trait(block),
                        names: item_names(item).into_iter().collect(),
                        body: gated_text(&scope.gates, item_text(source, item)),
                    })
            }
            other => {
                if let Some((name, kind)) = describe(other) {
                    let mut names = item_names(other);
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
                            gate: join_gates(&gates),
                        });
                }
            }
        }
    }
}
fn collect_renames(tree: &UseTree, out: &mut Vec<(String, String)>) {
    match tree {
        UseTree::Rename(rename) if rename.ident != "self" => {
            out.push((rename.ident.to_string(), rename.rename.to_string()))
        }
        UseTree::Path(step) => collect_renames(&step.tree, out),
        UseTree::Group(group) => {
            for item in &group.items {
                collect_renames(item, out);
            }
        }
        _ => {}
    }
}
fn cfg_predicates(attrs: &[Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg"))
        .filter_map(|attr| attr.meta.require_list().ok())
        .map(|list| list.tokens.to_string())
        .collect()
}
fn join_gates(predicates: &[String]) -> Option<String> {
    match predicates {
        [] => None,
        [only] => Some(only.clone()),
        many => Some(format!("all({})", many.join(", "))),
    }
}
fn gated_text(gates: &[String], text: String) -> String {
    match join_gates(gates) {
        Some(gate) => format!("#[cfg({gate})]\n{text}"),
        None => text,
    }
}
fn describe(item: &Item) -> Option<(String, ObjectKind)> {
    let (ident, kind) = match item {
        Item::Struct(i) => (&i.ident, ObjectKind::Struct),
        Item::Enum(i) => (&i.ident, ObjectKind::Enum),
        Item::Union(i) => (&i.ident, ObjectKind::Union),
        Item::Trait(i) => (&i.ident, ObjectKind::Trait),
        Item::Type(i) => (&i.ident, ObjectKind::TypeAlias),
        Item::Fn(i) => (&i.sig.ident, ObjectKind::Function),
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
        Item::Mod(i) => &i.attrs,
        Item::Impl(i) => &i.attrs,
        _ => &[],
    }
}
fn impl_target(block: &ItemImpl) -> Option<String> {
    let name = type_name(&block.self_ty)?;
    let generic = block.generics.type_params().any(|param| param.ident == name);
    (!generic).then_some(name)
}
fn impl_trait(block: &ItemImpl) -> Option<String> {
    let (_, path, _) = block.trait_.as_ref()?;
    path.segments.last().map(|segment| segment.ident.to_string())
}
fn type_name(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(path) => path.path.segments.last().map(|s| s.ident.to_string()),
        Type::Reference(reference) => type_name(&reference.elem),
        _ => None,
    }
}
#[cfg(test)]
#[path = "test/collect.rs"]
mod tests;
