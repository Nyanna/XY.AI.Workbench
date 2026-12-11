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
    let rules = validated_rules(&config)?;
    let excluded: Vec<_> = config
        .excluded_paths
        .iter()
        .map(|path| project.join(path))
        .collect();
    let mut parser = rust_parser()?;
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
        let layers = config.layer_layout(&source_root, None);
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
        if entry.file_type()?.is_dir()
            && is_project_test_directory(&config, &entry.file_name())
        {
            read_sources(&entry.path(), &excluded, &mut tests)?;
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
        let tree = parse_source(parser, path, &source)?;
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
        run_file_rules(&file, rules, report);
    }
    Ok(())
}
/// Checks a virtual Rust file using the nearest ancestor `rust-check.toml`, if any.
pub fn check_file_candidate(
    path: &Path,
    source: &str,
) -> Result<Vec<Diagnostic>, Box<dyn Error>> {
    if path.extension().is_none_or(|extension| extension != "rs") {
        return Ok(Vec::new());
    }
    let path = resolve_candidate_path(path)?;
    let Some((project, config)) = find_candidate_config(&path)? else {
        return Ok(Vec::new());
    };
    let rules = validated_rules(&config)?;
    let relative = path.strip_prefix(project)?;
    if config.excluded_paths.iter().any(|prefix| relative.starts_with(prefix)) {
        return Ok(Vec::new());
    }
    let roots: Vec<_> = config
        .source_roots
        .iter()
        .map(|root| project.join(root))
        .filter(|root| path.starts_with(root))
        .collect();
    let in_project_tests = relative
        .iter()
        .next()
        .is_some_and(|name| {
            relative.iter().count() > 1 && is_project_test_directory(&config, name)
        });
    if roots.is_empty() && !in_project_tests {
        return Ok(Vec::new());
    }
    let tree = parse_source(&mut rust_parser()?, &path, source)?;
    let mut report = Vec::new();
    if roots.is_empty() {
        run_file_rules(
            &SourceFile {
                config: &config,
                layers: None,
                path: &path,
                relative,
                project_relative: relative,
                root: tree.root_node(),
                source,
            },
            &rules,
            &mut report,
        );
    } else {
        for root in &roots {
            let layers = config.layer_layout(root, Some(&path));
            run_file_rules(
                &SourceFile {
                    config: &config,
                    layers: layers.as_ref(),
                    path: &path,
                    relative: path.strip_prefix(root)?,
                    project_relative: relative,
                    root: tree.root_node(),
                    source,
                },
                &rules,
                &mut report,
            );
        }
    }
    report.sort();
    report.dedup();
    Ok(report)
}
fn resolve_candidate_path(path: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let absolute = std::path::absolute(path)?;
    let resolve = || -> std::io::Result<PathBuf> {
        match absolute.canonicalize() {
            Ok(path) => Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                match fs::symlink_metadata(&absolute) {
                    Err(missing) if missing.kind() == std::io::ErrorKind::NotFound => {
                        Ok(
                            absolute
                                .parent()
                                .unwrap()
                                .canonicalize()?
                                .join(absolute.file_name().unwrap()),
                        )
                    }
                    _ => Err(error),
                }
            }
            Err(error) => Err(error),
        }
    };
    resolve().map_err(|error| format!("{}: {error}", path.display()).into())
}
fn find_candidate_config(
    path: &Path,
) -> Result<Option<(&Path, Config)>, Box<dyn Error>> {
    for directory in path.ancestors().skip(1) {
        let config_path = directory.join("rust-check.toml");
        match fs::symlink_metadata(&config_path) {
            Ok(metadata) if metadata.is_file() || metadata.is_symlink() => {
                let source = fs::read_to_string(&config_path)
                    .map_err(|error| format!("{}: {error}", config_path.display()))?;
                return Ok(Some((directory, Config::parse(&config_path, &source)?)));
            }
            Ok(_) => {
                return Err(
                    format!("{}: not a configuration file", config_path.display()).into(),
                );
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!("{}: {error}", config_path.display()).into());
            }
        }
    }
    Ok(None)
}
fn is_project_test_directory(config: &Config, name: &std::ffi::OsStr) -> bool {
    name == "test" || name == "tests" || config.is_test_directory(name)
}
fn validated_rules(config: &Config) -> Result<Vec<&'static dyn Rule>, Box<dyn Error>> {
    if config.source_roots.is_empty() {
        return Err("source_roots must not be empty".into());
    }
    config.validate()?;
    let rules = rules(config)?;
    for rule in &rules {
        rule.validate(config)?;
    }
    Ok(rules)
}
fn rust_parser() -> Result<Parser, Box<dyn Error>> {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into())?;
    Ok(parser)
}
fn parse_source(
    parser: &mut Parser,
    path: &Path,
    source: &str,
) -> Result<tree_sitter::Tree, Box<dyn Error>> {
    parser
        .parse(source, None)
        .ok_or_else(|| format!("could not parse {}", path.display()).into())
}
fn run_file_rules(
    file: &SourceFile<'_>,
    rules: &[&dyn Rule],
    report: &mut Vec<Diagnostic>,
) {
    for rule in rules {
        if file.root.has_error() {
            rule.check_invalid_file(file, report);
        } else {
            rule.check_file(file, report);
        }
    }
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
