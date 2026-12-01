use std::fs;
use std::path::Path;
use crate::error::{Error, Result};
use crate::ir::{Conflicts, ObjectTable, Project};
use crate::parser::files::source_files;
use crate::parser::gates::{declarations, file_gates};
use crate::parser::manifest::read_manifest;
use std::collections::BTreeMap;
use crate::parser::collect::{collect_items, Collected, Member};
use crate::parser::dependencies::usage;
pub fn parse_project(root: &Path) -> Result<Project> {
    if !root.is_dir() {
        return Err(Error::NotFound(root.to_path_buf()));
    }
    let mut parsed = Vec::new();
    let mut declared = Vec::new();
    for file in source_files(root)? {
        let text = fs::read_to_string(&file)?;
        let ast = syn::parse_file(&text)
            .map_err(|error| Error::Parse {
                path: file.clone(),
                message: error.to_string(),
            })?;
        declarations(&file, &ast.items, &mut declared);
        parsed.push((file, text, ast));
    }
    let mut collected = Collected::default();
    collected.file_gates = file_gates(&declared);
    for (file, text, ast) in &parsed {
        collect_items(file, text, &ast.items, &mut collected);
    }
    let mut origins = Conflicts::new();
    for located in &collected.objects {
        origins.record(&located.object.name, &located.file);
    }
    let duplicates = origins.duplicates();
    if !duplicates.is_empty() {
        return Err(Error::NameConflicts(duplicates));
    }
    let mut project = Project::new(root.to_path_buf());
    project.manifest = read_manifest(root)?;
    for located in collected.objects {
        if let Some(gate) = located.gate {
            project.gates.insert(located.object.name.clone(), gate);
        }
        project.objects.insert(located.object);
    }
    for member in &collected.members {
        project.members.insert(member.name.clone(), member.owner.clone());
    }
    link_members(&mut project.objects, &collected.members);
    project.qualifiers = collected.modules;
    if let Some(package) = &project.manifest.package {
        project.qualifiers.insert(package.replace('-', "_"));
    } else if let Some(name) = root_module(root) {
        project.qualifiers.insert(name);
    }
    project.objects.resolve_dependencies();
    Ok(project)
}
fn root_module(root: &Path) -> Option<String> {
    let name = root.file_name()?.to_str()?;
    let identifier = !name.starts_with(|c: char| c.is_ascii_digit()) && !name.is_empty()
        && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    identifier.then(|| name.to_string())
}
fn link_members(table: &mut ObjectTable, members: &[Member]) {
    let mut by_ident: BTreeMap<&str, Vec<&Member>> = BTreeMap::new();
    for member in members.iter().filter(|member| member.inherent) {
        by_ident.entry(member.ident.as_str()).or_default().push(member);
    }
    let mut links = Vec::new();
    for object in table.iter() {
        let Some(found) = usage(&object.body) else {
            continue;
        };
        for ident in found.names.union(&found.calls) {
            for member in by_ident.get(ident.as_str()).into_iter().flatten() {
                let typed = member
                    .target
                    .as_ref()
                    .is_some_and(|target| found.names.contains(target));
                let called = found.calls.contains(ident);
                if (called || typed) && member.name != object.name {
                    links.push((object.name.clone(), member.name.clone()));
                }
            }
        }
    }
    for (owner, dependency) in links {
        table.add_dependencies(&owner, [dependency]);
    }
}
#[cfg(test)]
#[path = "test/project.rs"]
mod tests;
