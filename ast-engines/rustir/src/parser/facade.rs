use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use syn::{File, Item, UseTree, Visibility};
use crate::error::{RustirError, RustirResult};
use crate::ir::{conjoin, RootExport};
use crate::parser::collect::describe;
use crate::parser::gates::{cfg_predicates, targets};
use crate::error::RustirError::Parse;
use crate::ir::ObjectKind::Macro;
use syn::Item::{Const, Enum, ExternCrate, Fn, Mod, Static, Struct, Trait, TraitAlias, Type, Union, Use};
use syn::UseTree::{Glob, Group, Name, Path as UseTreePath, Rename};
pub type Sources = BTreeMap<PathBuf, (String, File)>;
pub fn root_exports(root: &Path, sources: &Sources) -> RustirResult<Vec<RootExport>> {
    let mut exports = Vec::new();
    for item in &sources[root].1.items {
        if !matches!(visibility(item), Some(Visibility::Public(_))) {
            continue;
        }
        match item {
            Use(import) if import.leading_colon.is_none() => {
                let mut entries = Vec::new();
                explicit_paths(&import.tree, &mut Vec::new(), &mut entries)
                    .map_err(|message| invalid(root, message))?;
                let predicates = cfg_predicates(&import.attrs);
                let gate = conjoin(predicates.iter().map(String::as_str));
                for (path, name) in entries {
                    let segments = match path.first().map(String::as_str) {
                        Some("crate" | "self") => &path[1..],
                        _ => &path[..],
                    };
                    let scope = Module {
                        file: root,
                        items: &sources[root].1.items,
                        nest: Vec::new(),
                        root: true,
                    };
                    let target = scope
                        .resolve(sources, segments)
                        .ok_or_else(|| {
                            invalid(
                                root,
                                format!(
                                    "cannot resolve public re-export `{}` to a directly defined public object",
                                    path.join("::")
                                ),
                            )
                        })?;
                    exports
                        .push(RootExport {
                            name,
                            target,
                            gate: gate.clone(),
                        });
                }
            }
            other => {
                let (name, _) = describe(other)
                    .ok_or_else(|| {
                        invalid(
                            root,
                            "only direct public objects and explicit internal re-exports are supported",
                        )
                    })?;
                exports
                    .push(RootExport {
                        target: name.clone(),
                        name,
                        gate: None,
                    });
            }
        }
    }
    Ok(exports)
}
fn invalid(root: &Path, message: impl Into<String>) -> RustirError {
    Parse {
        path: root.to_path_buf(),
        message: message.into(),
    }
}
fn explicit_paths(
    tree: &UseTree,
    prefix: &mut Vec<String>,
    out: &mut Vec<(Vec<String>, String)>,
) -> Result<(), &'static str> {
    match tree {
        UseTreePath(path) => {
            prefix.push(path.ident.to_string());
            explicit_paths(&path.tree, prefix, out)?;
            prefix.pop();
        }
        Group(group) => {
            for entry in &group.items {
                explicit_paths(entry, prefix, out)?;
            }
        }
        Name(name) => {
            let name = name.ident.to_string();
            explicit_leaf(prefix, &name, &name, out)?;
        }
        Rename(rename) => {
            explicit_leaf(
                prefix,
                &rename.ident.to_string(),
                &rename.rename.to_string(),
                out,
            )?;
        }
        Glob(_) => return Err("public glob re-exports are not supported"),
    }
    Ok(())
}
fn explicit_leaf(
    prefix: &[String],
    target: &str,
    name: &str,
    out: &mut Vec<(Vec<String>, String)>,
) -> Result<(), &'static str> {
    if matches!(target, "self" | "super" | "crate") || name == "_" {
        return Err("public re-exports must name a supported object and a public name");
    }
    let mut path = prefix.to_vec();
    path.push(target.to_string());
    out.push((path, name.to_string()));
    Ok(())
}
struct Module<'a> {
    file: &'a Path,
    items: &'a [Item],
    nest: Vec<String>,
    root: bool,
}
impl Module<'_> {
    fn resolve(&self, sources: &Sources, path: &[String]) -> Option<String> {
        let (head, rest) = path.split_first()?;
        if rest.is_empty() {
            return self
                .items
                .iter()
                .find_map(|item| {
                    let (name, kind) = describe(item)?;
                    (name == *head && kind != Macro
                        && matches!(visibility(item), Some(Visibility::Public(_))))
                        .then_some(name)
                });
        }
        let mut modules = self
            .items
            .iter()
            .filter_map(|item| match item {
                Mod(module) if module.ident.to_string() == *head => Some(module),
                _ => None,
            });
        let module = modules.next()?;
        if modules.next().is_some() {
            return None;
        }
        if let Some((_, items)) = &module.content {
            let mut nest = self.nest.clone();
            nest.push(head.clone());
            return Module {
                file: self.file,
                items,
                nest,
                root: self.root,
            }
                .resolve(sources, rest);
        }
        let candidates = targets(self.file, &self.nest, module, self.root);
        let mut found = candidates.iter().filter_map(|path| source(sources, path));
        let (file, (_, ast)) = found.next()?;
        if found.next().is_some() {
            return None;
        }
        Module {
            file,
            items: &ast.items,
            nest: Vec::new(),
            root: false,
        }
            .resolve(sources, rest)
    }
}
fn source<'a>(
    sources: &'a Sources,
    path: &Path,
) -> Option<(&'a PathBuf, &'a (String, File))> {
    sources
        .get_key_value(path)
        .or_else(|| {
            let canonical = path.canonicalize().ok()?;
            sources
                .iter()
                .find(|(file, _)| {
                    file.canonicalize().is_ok_and(|path| path == canonical)
                })
        })
}
fn visibility(item: &Item) -> Option<&Visibility> {
    match item {
        Const(i) => Some(&i.vis),
        Enum(i) => Some(&i.vis),
        ExternCrate(i) => Some(&i.vis),
        Fn(i) => Some(&i.vis),
        Mod(i) => Some(&i.vis),
        Static(i) => Some(&i.vis),
        Struct(i) => Some(&i.vis),
        Trait(i) => Some(&i.vis),
        TraitAlias(i) => Some(&i.vis),
        Type(i) => Some(&i.vis),
        Union(i) => Some(&i.vis),
        Use(i) => Some(&i.vis),
        _ => None,
    }
}
#[cfg(test)]
#[path = "test/facade.rs"]
mod tests;
