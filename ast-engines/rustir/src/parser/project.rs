use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use crate::error::RustirResult;
use crate::ir::{Conflicts, ObjectTable, Project};
use crate::parser::collect::{collect_items, Collected, Member};
use crate::parser::dependencies::usage;
use crate::parser::external::collect_external_objects;
use crate::parser::facade::{root_exports, Sources};
use crate::parser::files::source_files;
use crate::parser::gates::{declarations, file_gates};
use crate::parser::manifest::read_manifest;
use crate::error::RustirError::{NameConflicts, NotFound, Parse};
use std::fs::read_to_string;
use std::mem::take;
use syn::parse_file;
pub fn parse_project(root: &Path) -> RustirResult<Project> {
    if !root.is_dir() {
        return Err(NotFound(root.to_path_buf()));
    }
    let mut project = Project::new(root.to_path_buf());
    project.manifest = read_manifest(root)?;
    let lib = match &project.manifest.lib_path {
        Some(path) => Some(root.join(path)),
        None => {
            Some(root.join("src/lib.rs"))
                .filter(|path| path.is_file())
                .or_else(|| {
                    let path = root.join("lib.rs");
                    (!root.join("Cargo.toml").is_file() && path.is_file())
                        .then_some(path)
                })
        }
    };
    let main = root.join("src/main.rs");
    let (parsed, lib) = load_sources(root, lib)?;
    let mut declared = Vec::new();
    for (file, (_, ast)) in &parsed {
        declarations(
            file,
            &ast.items,
            &mut declared,
            lib.as_ref() == Some(file) || *file == main,
        );
    }
    let mut collected = Collected::default();
    collected.file_gates = file_gates(&declared);
    for (_, ast) in parsed.values() {
        collected.variants.record(&ast.items);
    }
    for (file, (text, ast)) in &parsed {
        collect_items(file, text, &ast.items, &mut collected);
    }
    project.qualifiers = take(&mut collected.modules);
    if let Some(package) = &project.manifest.package {
        project.qualifiers.insert(package.replace('-', "_"));
    } else if let Some(name) = root_module(root) {
        project.qualifiers.insert(name);
    }
    for (_, ast) in parsed.values() {
        collect_external_objects(
            ast,
            &project.manifest.dependency_crates,
            &project.qualifiers,
            &mut project.external_objects,
        );
    }
    let mut origins = Conflicts::new();
    for located in &collected.objects {
        let object = &located.object;
        origins.record(&object.name, &located.file);
        if object.kind.lives_in_type_namespace() {
            if let Some(external) = project
                .external_objects
                .get(&object.name)
                .filter(|object| object.is_type)
            {
                origins.record_external(&object.name, &external.path);
            }
        }
    }
    let duplicates = origins.duplicates();
    if !duplicates.is_empty() {
        return Err(NameConflicts(duplicates));
    }
    if let Some(lib) = &lib {
        project.root_exports = root_exports(lib, &parsed)?;
    }
    if parsed
        .get(&main)
        .is_some_and(|(_, ast)| {
            ast.items
                .iter()
                .any(|item| {
                    matches!(
                        item, syn::Item::Fn(function) if function.sig.ident == "main"
                    )
                })
        })
    {
        project.binary_entry = Some("main".into());
    }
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
    project.objects.resolve_dependencies();
    Ok(project)
}
fn load_sources(
    root: &Path,
    lib: Option<PathBuf>,
) -> RustirResult<(Sources, Option<PathBuf>)> {
    let mut files = source_files(root)?;
    let lib = if let Some(lib) = lib {
        if !lib.is_file() {
            return Err(NotFound(lib));
        }
        if files.contains(&lib) {
            Some(lib)
        } else {
            let canonical = lib.canonicalize()?;
            if let Some(file) = files
                .iter()
                .find(|file| file.canonicalize().is_ok_and(|path| path == canonical))
            {
                Some(file.clone())
            } else {
                files.push(lib.clone());
                Some(lib)
            }
        }
    } else {
        None
    };
    let mut parsed = Sources::new();
    for file in files {
        let text = read_to_string(&file)?;
        let ast = parse_file(&text)
            .map_err(|error| Parse {
                path: file.clone(),
                message: error.to_string(),
            })?;
        parsed.insert(file, (text, ast));
    }
    Ok((parsed, lib))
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
