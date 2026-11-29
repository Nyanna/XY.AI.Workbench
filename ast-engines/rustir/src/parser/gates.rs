use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use syn::{Attribute, Expr, Item, ItemMod, Lit, Meta};

#[derive(Debug)]
pub struct Declaration {
    pub file: PathBuf,
    pub targets: Vec<PathBuf>,
    pub gates: Vec<String>,
}

pub fn cfg_predicates(attrs: &[Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg"))
        .filter_map(|attr| attr.meta.require_list().ok())
        .map(|list| list.tokens.to_string())
        .collect()
}

pub fn declarations(file: &Path, items: &[Item], out: &mut Vec<Declaration>) {
    walk(file, items, &[], &mut Vec::new(), out);
}

pub fn file_gates(declarations: &[Declaration]) -> BTreeMap<PathBuf, Vec<String>> {
    let mut gates: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for _ in 0..=declarations.len() {
        let mut changed = false;
        for declaration in declarations {
            let mut combined = gates.get(&declaration.file).cloned().unwrap_or_default();
            combined.extend(declaration.gates.iter().cloned());
            if combined.is_empty() {
                continue;
            }
            for target in &declaration.targets {
                if gates.get(target) != Some(&combined) {
                    gates.insert(target.clone(), combined.clone());
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    gates
}

fn walk(
    file: &Path,
    items: &[Item],
    inherited: &[String],
    nest: &mut Vec<String>,
    out: &mut Vec<Declaration>,
) {
    for item in items {
        let Item::Mod(module) = item else { continue };
        let mut gates = inherited.to_vec();
        gates.extend(cfg_predicates(&module.attrs));
        match &module.content {
            Some((_, inner)) => {
                nest.push(module.ident.to_string());
                walk(file, inner, &gates, nest, out);
                nest.pop();
            }
            None => {
                out.push(Declaration {
                    file: file.to_path_buf(),
                    targets: targets(file, nest, module),
                    gates,
                })
            }
        }
    }
}

fn module_dir(file: &Path) -> PathBuf {
    let parent = file.parent().map(Path::to_path_buf).unwrap_or_default();
    match file.file_stem().and_then(|stem| stem.to_str()) {
        Some("lib" | "main" | "mod") | None => parent,
        Some(stem) => parent.join(stem),
    }
}

fn targets(file: &Path, nest: &[String], module: &ItemMod) -> Vec<PathBuf> {
    let mut base = module_dir(file);
    base.extend(nest);
    if let Some(path) = path_attribute(&module.attrs) {
        let dir = if nest.is_empty() {
            file.parent().map(Path::to_path_buf).unwrap_or_default()
        } else {
            base
        };
        return vec![dir.join(path)];
    }
    let name = module.ident.to_string();
    vec![base.join(format!("{name}.rs")), base.join(&name).join("mod.rs")]
}

fn path_attribute(attrs: &[Attribute]) -> Option<String> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("path"))
        .find_map(|attr| {
            let Meta::NameValue(pair) = &attr.meta else { return None };
            let Expr::Lit(literal) = &pair.value else { return None };
            match &literal.lit {
                Lit::Str(text) => Some(text.value()),
                _ => None,
            }
        })
}

#[cfg(test)]
#[path = "test/gates.rs"]
mod tests;
