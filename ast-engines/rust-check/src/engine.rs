use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use tree_sitter::Parser;
use crate::config::Config;
use crate::diagnostic::Diagnostic;
use crate::registry::rules;
use crate::rule::{SourceFile, SourceRoot};
use std::collections::BTreeSet;
use crate::rule::Rule;
pub fn check_project(project: &Path) -> Result<Vec<Diagnostic>, Box<dyn Error>> {
    let config = Config::load(project)?;
    if config.source_roots.is_empty() {
        return Err("source_roots must not be empty".into());
    }
    config.validate()?;
    let excluded: Vec<_> = config
        .excluded_paths
        .iter()
        .map(|path| project.join(path))
        .collect();
    let rules = rules(&config)?;
    for rule in &rules {
        rule.validate(&config)?;
    }
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into())?;
    let mut report = Vec::new();
    let mut checked_files = BTreeSet::new();
    for relative_root in &config.source_roots {
        let source_root = project.join(relative_root);
        let mut files = Vec::new();
        read_sources(&source_root, &excluded, &mut files)?;
        if files.is_empty() {
            return Err(
                format!("no Rust sources found in {}", source_root.display()).into(),
            );
        }
        let layers = config.layer_layout(&source_root);
        let root = SourceRoot {
            layers: layers.as_ref(),
            path: &source_root,
            files: &files,
        };
        for rule in &rules {
            rule.check_source_root(&root, &mut report);
        }
        check_files(project, &root, &config, &rules, &mut parser, &mut report)?;
        checked_files.extend(files);
    }
    let mut tests = Vec::new();
    for entry in fs::read_dir(project)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir()
            && (entry.file_name() == "test" || entry.file_name() == "tests"
                || config.is_test_directory(&entry.file_name()))
        {
            read_sources(&path, &excluded, &mut tests)?;
        }
    }
    tests.retain(|path| !checked_files.contains(path));
    let root = SourceRoot {
        layers: None,
        path: project,
        files: &tests,
    };
    check_files(project, &root, &config, &rules, &mut parser, &mut report)?;
    report.sort();
    report.dedup();
    Ok(report)
}
fn check_files(
    project: &Path,
    root: &SourceRoot<'_>,
    config: &Config,
    rules: &[&dyn Rule],
    parser: &mut Parser,
    report: &mut Vec<Diagnostic>,
) -> Result<(), Box<dyn Error>> {
    for path in root.files {
        let source = fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let tree = parser
            .parse(&source, None)
            .ok_or_else(|| format!("could not parse {}", path.display()))?;
        let relative = path.strip_prefix(root.path)?;
        let file = SourceFile {
            config,
            layers: root.layers,
            path,
            relative,
            project_relative: path.strip_prefix(project).unwrap_or(relative),
            root: tree.root_node(),
            source: &source,
        };
        for rule in rules {
            if file.root.has_error() {
                rule.check_invalid_file(&file, report);
            } else {
                rule.check_file(&file, report);
            }
        }
    }
    Ok(())
}
fn read_sources(
    dir: &Path,
    excluded: &[PathBuf],
    files: &mut Vec<PathBuf>,
) -> Result<(), Box<dyn Error>> {
    if excluded.iter().any(|path| dir.starts_with(path)) {
        return Ok(());
    }
    let entries = fs::read_dir(dir)
        .map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if excluded.iter().any(|prefix| path.starts_with(prefix)) {
            continue;
        }
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            read_sources(&path, excluded, files)?;
        } else if file_type.is_file()
            && path.extension().is_some_and(|extension| extension == "rs")
        {
            files.push(path);
        }
    }
    Ok(())
}
