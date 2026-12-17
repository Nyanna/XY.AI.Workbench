use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use crate::emit::declare::{module_declarations, Declaration};
use crate::emit::fold::fold_small;
use crate::emit::layout::Layout;
use crate::emit::module::{module_source, test_declarations};
use crate::emit::root::{
    cargo_source, invalid_export, lib_source, main_source, package_name, Declared,
    GENERATED_MARK,
};
use crate::error::RustirResult;
use crate::ir::{dependents, test_only_dependencies, ObjectKind, Project};
use crate::emit::assemble::assemble;
use crate::error::RustirError::{NotFound, TargetNotEmpty};
use crate::ir::ObjectKind::Macro;
use std::fs::{
    copy, create_dir_all, read_dir, read_to_string, remove_dir_all, remove_file, write,
};
pub fn write_crate(
    project: &Project,
    target: &Path,
    fold_below: usize,
) -> RustirResult<()> {
    validate_exports(project)?;
    prepare_target(target)?;
    let package = package_name(project);
    let (entry, report) = write_modules(project, &target.join("src"), fold_below)?;
    if let Some(module) = &entry {
        write(target.join("src/main.rs"), main_source(&package, module))?;
    }
    let manifest = cargo_source(project, &package, entry.is_some());
    write(target.join("Cargo.toml"), manifest)?;
    write(target.join("test-only-objects.txt"), report)?;
    Ok(())
}
pub fn write_sources(
    project: &Project,
    target: &Path,
    fold_below: usize,
) -> RustirResult<()> {
    validate_exports(project)?;
    let manifest = target.join("Cargo.toml");
    if !manifest.is_file() {
        return Err(NotFound(manifest));
    }
    let src = target.join("src");
    let target_bin = src.join("bin");
    let source_bin = project
        .cargo_bin_dir
        .as_deref()
        .filter(|path| path.is_dir())
        .map(|path| path.canonicalize())
        .transpose()?;
    let keep_bin = source_bin
        .as_ref()
        .is_some_and(|source| {
            target_bin.canonicalize().is_ok_and(|target| target == *source)
        });
    if src.is_dir() {
        for entry in read_dir(&src)? {
            let entry = entry?;
            if keep_bin && entry.file_name() == "bin" {
                continue;
            }
            if entry.file_type()?.is_dir() {
                remove_dir_all(entry.path())?;
            } else {
                remove_file(entry.path())?;
            }
        }
    }
    let (_, report) = write_modules(project, &src, fold_below)?;
    if let Some(source) = source_bin.filter(|_| !keep_bin) {
        copy_bin_tree(&source, &target_bin)?;
    }
    write(target.join("test-only-objects.txt"), report)?;
    Ok(())
}
fn copy_bin_tree(source: &Path, target: &Path) -> RustirResult<()> {
    create_dir_all(target)?;
    for entry in read_dir(source)? {
        let entry = entry?;
        let path = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_bin_tree(&entry.path(), &path)?;
        } else {
            copy(entry.path(), path)?;
        }
    }
    Ok(())
}
fn validate_exports(project: &Project) -> RustirResult<()> {
    for export in &project.root_exports {
        let supported = project
            .objects
            .get(&export.target)
            .is_some_and(|object| {
                !matches!(object.kind, ObjectKind::Macro | ObjectKind::Impl)
                    && !project.members.contains_key(&object.name)
            });
        if !supported {
            return Err(invalid_export(export));
        }
    }
    Ok(())
}
fn module_file(src: &Path, module: &str) -> PathBuf {
    let mut path = src.to_path_buf();
    path.extend(module.split("::"));
    path.set_extension("rs");
    path
}
fn hosted_file(src: &Path, module: &str) -> PathBuf {
    let mut parts: Vec<&str> = module.split("::").collect();
    let leaf = parts.pop().unwrap_or(module);
    parts.pop();
    let host = parts.pop().unwrap_or(leaf);
    let mut path = src.to_path_buf();
    path.extend(parts);
    path.extend(["test", host, leaf]);
    path.set_extension("rs");
    path
}
fn write_file(path: &Path, text: &str) -> RustirResult<()> {
    if let Some(parent) = path.parent() {
        create_dir_all(parent)?;
    }
    write(path, text)?;
    Ok(())
}
struct Summary {
    public: bool,
    macros: bool,
}
fn write_directory(
    layout: &Layout,
    declared: &BTreeMap<&str, &Declared>,
    key: &str,
    dir: &Path,
    root: bool,
) -> RustirResult<(String, Summary)> {
    let mut items = Vec::new();
    let mut total = Summary {
        public: false,
        macros: false,
    };
    for child in layout.children(key) {
        let (summary, gate) = match &child.object {
            Some(object) => {
                let item = declared[object.as_str()];
                (
                    Summary {
                        public: item.public,
                        macros: item.kind == Macro,
                    },
                    item.gate.clone(),
                )
            }
            None => {
                let inner = if key.is_empty() {
                    child.name.clone()
                } else {
                    format!("{key}::{}", child.name)
                };
                let (_, summary) = write_directory(
                    layout,
                    declared,
                    &inner,
                    &dir.join(&child.name),
                    false,
                )?;
                (summary, None)
            }
        };
        total.public |= summary.public;
        total.macros |= summary.macros;
        items
            .push(Declaration {
                name: child.name.clone(),
                public: summary.public,
                macros: summary.macros,
                gate,
            });
    }
    let text = module_declarations(&items);
    if !root {
        write_file(&dir.join("mod.rs"), &text)?;
    }
    Ok((text, total))
}
fn write_modules(
    project: &Project,
    src: &Path,
    fold_below: usize,
) -> RustirResult<(Option<String>, String)> {
    let test_only = test_only_dependencies(project);
    let (assembled, absorbed) = assemble(project);
    let folded = fold_small(&assembled, fold_below);
    let project = &folded.project;
    let mut layout = if project.root_exports.is_empty() {
        Layout::new(&project.objects, &project.gates)
    } else {
        Layout::with_exports(&project.objects, &project.gates, &project.root_exports)
    };
    for (object, host) in &folded.hosts {
        layout.share_module(object, host);
    }
    let incoming = dependents(&project.objects);
    create_dir_all(src)?;
    let mut declared = Vec::new();
    let mut entry = None;
    for object in project.objects.iter() {
        let Some(module) = layout.module(&object.name) else {
            continue;
        };
        let is_entry = project.binary_entry.as_deref() == Some(object.name.as_str());
        let rendered = module_source(project, &layout, &incoming, object, is_entry);
        if layout.is_hosted(&object.name) {
            write_file(&hosted_file(src, module), &rendered.text)?;
            continue;
        }
        let file = module_file(src, module);
        write_file(&file, &rendered.text)?;
        if let Some(text) = test_declarations(project, &layout, module) {
            let stem = module.rsplit("::").next().unwrap_or(module);
            let folder = file.parent().unwrap_or(src).join("test");
            write_file(&folder.join(format!("{stem}.rs")), &text)?;
        }
        if is_entry {
            entry = Some(module.to_string());
        }
        declared
            .push(Declared {
                name: object.name.clone(),
                kind: object.kind,
                public: is_entry && rendered.public,
                gate: project.gates.get(&object.name).cloned(),
            });
    }
    let by_name: BTreeMap<&str, &Declared> = declared
        .iter()
        .map(|item| (item.name.as_str(), item))
        .collect();
    let (modules, _) = write_directory(&layout, &by_name, "", src, true)?;
    write(src.join("lib.rs"), lib_source(&modules, project, &layout)?)?;
    Ok((entry, test_only_report(test_only, &layout, &absorbed)))
}
fn test_only_report<'a>(
    names: impl IntoIterator<Item = &'a str>,
    layout: &Layout,
    absorbed: &BTreeMap<String, String>,
) -> String {
    let src = Path::new("");
    let mut entries: Vec<_> = names
        .into_iter()
        .map(|name| {
            let rendered = absorbed.get(name).map_or(name, String::as_str);
            let path = layout
                .module(rendered)
                .map(|module| {
                    if layout.is_hosted(rendered) {
                        hosted_file(src, module)
                    } else {
                        module_file(src, module)
                    }
                });
            (path.is_none(), path, name)
        })
        .collect();
    entries.sort_unstable();
    let mut report = String::new();
    for (_, _, name) in entries {
        report.push_str(name);
        report.push('\n');
    }
    report
}
fn prepare_target(target: &Path) -> RustirResult<()> {
    if target.exists() {
        let occupied = !target.is_dir() || read_dir(target)?.next().is_some();
        if occupied && !is_generated(target) {
            return Err(TargetNotEmpty(target.to_path_buf()));
        }
        let src = target.join("src");
        if src.is_dir() {
            remove_dir_all(&src)?;
        }
    }
    create_dir_all(target)?;
    Ok(())
}
fn is_generated(target: &Path) -> bool {
    read_to_string(target.join("Cargo.toml"))
        .is_ok_and(|text| text.lines().next() == Some(GENERATED_MARK))
}
#[cfg(test)]
#[path = "test/tree.rs"]
mod tests;
