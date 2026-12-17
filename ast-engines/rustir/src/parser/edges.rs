use std::collections::BTreeMap;
use std::path::Path;
use crate::error::RustirResult;
use crate::ir::Project;
use crate::ir::ObjectKind::Macro;
use crate::parser::dependencies::macro_calls;
use crate::error::RustirError::{NotFound, Parse};
use std::fs::read_to_string;
pub fn load_edges(project: &mut Project, file: &Path) -> RustirResult<()> {
    if !file.is_file() {
        return Err(NotFound(file.to_path_buf()));
    }
    let text = read_to_string(file)?;
    let edges = read_edges(file, &text)?;
    for (owner, mut dependencies) in edges.dependencies {
        dependencies.retain(|name| !is_module(project, name));
        if let Some(object) = project.objects.get(&owner) {
            let is_macro = |name: &str| {
                project.objects.get(name).is_some_and(|target| target.kind == Macro)
            };
            if object.dependencies.iter().any(|name| is_macro(name)) {
                dependencies
                    .extend(
                        macro_calls(&object.body)
                            .into_iter()
                            .filter(|name| name != &owner && is_macro(name)),
                    );
            }
            for path in &object.dependencies {
                if project.objects.variant_import(path).is_some() {
                    dependencies.push(path.clone());
                }
            }
        }
        let parents: Vec<_> = dependencies
            .iter()
            .filter_map(|path| {
                project
                    .objects
                    .variant_import(path)
                    .map(|(parent, _)| parent.to_string())
            })
            .collect();
        dependencies.extend(parents);
        if let Some(parent) = project.members.get(&owner) {
            dependencies.push(parent.clone());
        }
        project.objects.set_dependencies(&owner, dependencies);
    }
    for (owner, aliases) in edges.aliases {
        if !project.objects.contains(&owner) {
            continue;
        }
        let (modules, objects): (BTreeMap<_, _>, BTreeMap<_, _>) = aliases
            .into_iter()
            .partition(|(_, target)| is_module(project, target));
        if !modules.is_empty() {
            project.module_aliases.insert(owner.clone(), modules.into_keys().collect());
        }
        if !objects.is_empty() {
            project.aliases.insert(owner, objects);
        }
    }
    Ok(())
}
fn is_module(project: &Project, name: &str) -> bool {
    project.qualifiers.contains(name) && !project.objects.contains(name)
}
#[derive(Debug, Default)]
struct Edges {
    dependencies: BTreeMap<String, Vec<String>>,
    aliases: BTreeMap<String, BTreeMap<String, String>>,
}
fn read_edges(file: &Path, text: &str) -> RustirResult<Edges> {
    let mut edges = Edges::default();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut columns = line.splitn(3, '\t');
        let owner = columns.next().unwrap_or_default();
        let dependency = columns
            .next()
            .ok_or_else(|| Parse {
                path: file.to_path_buf(),
                message: format!(
                    "line {}: expected <object><TAB><dependency>", index + 1
                ),
            })?;
        let list = edges.dependencies.entry(owner.to_string()).or_default();
        if dependency.is_empty() {
            continue;
        }
        list.push(dependency.to_string());
        if let Some(alias) = columns.next().filter(|alias| !alias.is_empty()) {
            edges
                .aliases
                .entry(owner.to_string())
                .or_default()
                .insert(alias.to_string(), dependency.to_string());
        }
    }
    Ok(edges)
}
#[cfg(test)]
#[path = "test/edges.rs"]
mod tests;
