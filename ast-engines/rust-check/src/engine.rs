use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use tree_sitter::Parser;
use crate::config::Config;
use crate::diagnostic::Diagnostic;
use crate::registry::rules;
use crate::rule::{SourceFile, SourceRoot};
pub fn check_project(project: &Path) -> Result<Vec<Diagnostic>, Box<dyn Error>> {
    let config = Config::load(project)?;
    if config.source_roots.is_empty() {
        return Err("source_roots must not be empty".into());
    }
    config.validate()?;
    let rules = rules(&config)?;
    for rule in &rules {
        rule.validate(&config)?;
    }
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into())?;
    let mut report = Vec::new();
    for relative_root in &config.source_roots {
        let source_root = project.join(relative_root);
        let mut files = Vec::new();
        read_sources(&source_root, &mut files)?;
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
        for path in &files {
            let source = fs::read_to_string(path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            let tree = parser
                .parse(&source, None)
                .ok_or_else(|| format!("could not parse {}", path.display()))?;
            let file = SourceFile {
                config: &config,
                layers: layers.as_ref(),
                path,
                relative: path.strip_prefix(&source_root)?,
                root: tree.root_node(),
                source: &source,
            };
            if file.root.has_error() {
                for rule in &rules {
                    rule.check_invalid_file(&file, &mut report);
                }
            } else {
                for rule in &rules {
                    rule.check_file(&file, &mut report);
                }
            }
        }
    }
    report.sort();
    report.dedup();
    Ok(report)
}
fn read_sources(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
    let entries = fs::read_dir(dir)
        .map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let path = entry.path();
        if file_type.is_dir() {
            read_sources(&path, files)?;
        } else if file_type.is_file()
            && path.extension().is_some_and(|extension| extension == "rs")
        {
            files.push(path);
        }
    }
    Ok(())
}
