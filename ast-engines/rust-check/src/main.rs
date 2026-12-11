mod config;
mod imports;
mod layout;
mod public_api;
mod syntax;

use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use tree_sitter::{Node, Parser};

use crate::config::{Config, Layers};
use crate::syntax::{children, nodes, text};

#[derive(Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Diagnostic {
    file: PathBuf,
    line: usize,
    rule: &'static str,
    message: String,
}

impl Diagnostic {
    pub(crate) fn at(
        file: &Path,
        node: Node<'_>,
        rule: &'static str,
        message: impl Into<String>,
    ) -> Self {
        let mut diagnostic = Self::file(file, rule, message);
        diagnostic.line = node.start_position().row + 1;
        diagnostic
    }

    pub(crate) fn file(file: &Path, rule: &'static str, message: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            line: 1,
            rule,
            message: message.into(),
        }
    }
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let project = args.next();
    if args.next().is_some() {
        eprintln!("usage: rust-check [PROJECT_DIR]");
        return ExitCode::from(2);
    }
    if project
        .as_ref()
        .is_some_and(|arg| arg == "--help" || arg == "-h")
    {
        println!("usage: rust-check [PROJECT_DIR]\n\nCheck Rust sources using PROJECT_DIR/rust-check.toml (default PROJECT_DIR: .).");
        return ExitCode::SUCCESS;
    }
    let project = project.map_or_else(|| PathBuf::from("."), PathBuf::from);
    match check_project(&project) {
        Ok(diagnostics) if diagnostics.is_empty() => ExitCode::SUCCESS,
        Ok(diagnostics) => {
            for diagnostic in diagnostics {
                let file = diagnostic
                    .file
                    .strip_prefix(&project)
                    .unwrap_or(&diagnostic.file);
                eprintln!(
                    "{}:{}: {}: {}",
                    file.display(),
                    diagnostic.line,
                    diagnostic.rule,
                    diagnostic.message
                );
            }
            ExitCode::from(1)
        }
        Err(error) => {
            eprintln!("rust-check: {error}");
            ExitCode::from(2)
        }
    }
}

fn read_sources(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let path = entry.path();
        if file_type.is_dir() {
            read_sources(&path, files)?;
        } else if file_type.is_file() && path.extension().is_some_and(|extension| extension == "rs")
        {
            files.push(path);
        }
    }
    Ok(())
}

fn read_source(file: &Path) -> Result<String, Box<dyn Error>> {
    fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()).into())
}

fn check_project(project: &Path) -> Result<Vec<Diagnostic>, Box<dyn Error>> {
    let config = Config::load(project)?;
    if config.source_roots.is_empty() {
        return Err("source_roots must not be empty".into());
    }
    if config.cfg_test_directory.as_deref().is_some_and(|directory| {
        let mut components = Path::new(directory).components();
        !matches!(components.next(), Some(std::path::Component::Normal(name)) if name == directory)
            || components.next().is_some()
    }) {
        return Err("cfg_test_directory must be a single directory name".into());
    }
    if config.layers.as_ref().is_some_and(|layers| {
        layers.ordered.is_empty()
            || layers.ordered.iter().collect::<BTreeSet<_>>().len() != layers.ordered.len()
    }) {
        return Err("layers.ordered must contain distinct layer names".into());
    }

    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into())?;
    let mut report = Vec::new();
    for relative_root in &config.source_roots {
        let source_root = project.join(relative_root);
        let layer_dirs = config
            .layers
            .as_ref()
            .map(|layers| check_layer_dirs(&source_root, layers, &mut report));
        let mut files = Vec::new();
        read_sources(&source_root, &mut files)?;
        if files.is_empty() {
            return Err(format!("no Rust sources found in {}", source_root.display()).into());
        }
        if let Some(entry) = config
            .layers
            .as_ref()
            .and_then(|layers| layers.entry_file.as_ref())
        {
            if !files.contains(&source_root.join(entry)) {
                report.push(Diagnostic::file(
                    &source_root.join(entry),
                    "layer-declarations",
                    "configured entry file is missing",
                ));
            }
        }
        for file in files {
            let relative = file.strip_prefix(&source_root)?;
            let source = read_source(&file)?;
            let tree = parser
                .parse(&source, None)
                .ok_or_else(|| format!("could not parse {}", file.display()))?;
            let root = tree.root_node();
            if root.has_error() {
                let error = nodes(root)
                    .find(|node| node.is_error() || node.is_missing())
                    .unwrap_or(root);
                report.push(Diagnostic::at(
                    &file,
                    error,
                    "rust-syntax",
                    "Tree-sitter could not parse Rust source",
                ));
                continue;
            }
            layout::check(&config, &file, relative, root, &source, &mut report);
            imports::check_aliases(&config, &file, root, &source, &mut report);
            imports::check_layers(&config, &file, relative, root, &source, &mut report);
            public_api::check(&config, &file, relative, root, &source, &mut report);
            if let Some(layers) = &config.layers {
                if layers.entry_file.as_deref() == Some(relative) {
                    check_layer_declarations(
                        &file,
                        root,
                        &source,
                        layer_dirs.as_deref().unwrap_or_default(),
                        &mut report,
                    );
                }
            }
        }
    }
    report.sort();
    report.dedup();
    Ok(report)
}

fn check_layer_dirs<'a>(
    root: &Path,
    layers: &'a Layers,
    report: &mut Vec<Diagnostic>,
) -> Vec<&'a str> {
    let present: Vec<_> = layers
        .ordered
        .iter()
        .filter(|name| root.join(name).is_dir())
        .map(String::as_str)
        .collect();
    if layers.contiguous_directories
        && (present.is_empty()
            || !present.iter().copied().eq(layers
                .ordered
                .iter()
                .map(String::as_str)
                .take(present.len())))
    {
        report.push(Diagnostic::file(
            root,
            "layer-directories",
            "layer directories must form a non-empty prefix of layers.ordered",
        ));
    }
    present
}

fn check_layer_declarations(
    file: &Path,
    root: Node<'_>,
    source: &str,
    layer_dirs: &[&str],
    report: &mut Vec<Diagnostic>,
) {
    let declared: BTreeSet<_> = children(root)
        .into_iter()
        .filter(|node| layout::external_module(*node))
        .filter_map(|node| node.child_by_field_name("name"))
        .map(|name| text(name, source))
        .collect();
    for layer in layer_dirs {
        if !declared.contains(layer) {
            report.push(Diagnostic::file(
                file,
                "layer-declarations",
                format!("missing external module declaration for layer `{layer}`"),
            ));
        }
    }
}
