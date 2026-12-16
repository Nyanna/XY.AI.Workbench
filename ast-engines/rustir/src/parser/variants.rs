use std::collections::{BTreeMap, BTreeSet};
use crate::parser::dependencies::Usage;
use crate::parser::external::explicit_imports;
use syn::Item;
use syn::Item::{Enum, Mod, Use};
#[derive(Debug, Default)]
pub(super) struct Variants {
    enums: BTreeMap<String, BTreeSet<String>>,
    modules: BTreeSet<String>,
}
impl Variants {
    pub fn record(&mut self, items: &[Item]) {
        for item in items {
            match item {
                Enum(item) => {
                    self.enums
                        .entry(item.ident.to_string())
                        .or_default()
                        .extend(
                            item.variants.iter().map(|variant| variant.ident.to_string()),
                        );
                }
                Mod(item) => {
                    self.modules.insert(item.ident.to_string());
                    if let Some((_, inner)) = &item.content {
                        self.record(inner);
                    }
                }
                _ => {}
            }
        }
    }
    pub fn imports(&self, items: &[Item]) -> VariantImports {
        let mut leaves = Vec::new();
        for item in items {
            if let Use(item) = item {
                explicit_imports(
                    &item.tree,
                    &mut Vec::new(),
                    item.leading_colon.is_some(),
                    &mut leaves,
                );
            }
        }
        let local = |root: &str| {
            matches!(root, "crate" | "self" | "super") || self.modules.contains(root)
        };
        let enums_in_scope: BTreeMap<_, _> = leaves
            .iter()
            .filter(|leaf| !leaf.absolute && local(&leaf.path[0]))
            .filter_map(|leaf| {
                let name = leaf.path.last()?;
                self.enums
                    .contains_key(name)
                    .then_some((leaf.binding.as_str(), name.as_str()))
            })
            .collect();
        let imports = leaves
            .iter()
            .filter(|leaf| !leaf.absolute && leaf.binding != "_")
            .filter_map(|leaf| {
                let (variant, prefix) = leaf.path.split_last()?;
                let (parent, modules) = prefix.split_last()?;
                let parent = match modules.first() {
                    Some(root) if local(root) => parent,
                    Some(_) => return None,
                    None => {
                        enums_in_scope.get(parent.as_str()).copied().unwrap_or(parent)
                    }
                };
                self.enums
                    .get(parent)?
                    .contains(variant)
                    .then(|| {
                        let mut path = format!("crate::{parent}::{variant}");
                        if leaf.binding != *variant {
                            path.push_str(" as ");
                            path.push_str(&leaf.binding);
                        }
                        (leaf.binding.clone(), (parent.to_string(), path))
                    })
            })
            .collect();
        VariantImports(imports)
    }
}
#[derive(Default)]
pub(super) struct VariantImports(BTreeMap<String, (String, String)>);
impl VariantImports {
    pub fn dependencies(&self, mut usage: Usage) -> BTreeSet<String> {
        for binding in usage.bindings {
            if let Some((parent, path)) = self.0.get(&binding) {
                usage.names.remove(&binding);
                usage.names.insert(parent.clone());
                usage.names.insert(path.clone());
            }
        }
        usage.names
    }
}
#[cfg(test)]
#[path = "test/variants.rs"]
mod tests;
