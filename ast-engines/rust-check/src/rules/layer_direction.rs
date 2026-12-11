use std::collections::BTreeSet;
use std::error::Error;
use std::path::Path;

use crate::config::Config;
use crate::diagnostic::Diagnostic;
use crate::imports::{imports, path_parts};
use crate::rule::{Rule, SourceFile};
use crate::syntax::{ancestors, production_nodes, text};

pub(crate) struct LayerDirection;

impl Rule for LayerDirection {
    fn validate(&self, config: &Config) -> Result<(), Box<dyn Error>> {
        if config.layers.as_ref().is_some_and(|layers| {
            layers.ordered.is_empty()
                || layers.ordered.iter().collect::<BTreeSet<_>>().len() != layers.ordered.len()
        }) {
            return Err("layers.ordered must contain distinct layer names".into());
        }
        Ok(())
    }

    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let Some(layers) = &file.config.layers else { return };
        if file.config.is_test_path(file.relative)
            || file.relative.file_name().is_some_and(|name| name == "tests.rs")
        {
            return;
        }
        let rank = |name| layers.ordered.iter().position(|layer| layer == name);
        let file_module = file_module(file.relative);
        for node in production_nodes(file.root, file.source) {
            let paths = match node.kind() {
                "use_declaration" => imports(node, file.source)
                    .into_iter()
                    .map(|entry| entry.path)
                    .collect(),
                "scoped_identifier" | "scoped_type_identifier"
                    if !ancestors(node).any(|parent| parent.kind() == "use_declaration")
                        && !node.parent().is_some_and(|parent| {
                            matches!(parent.kind(), "scoped_identifier" | "scoped_type_identifier")
                                && parent.child_by_field_name("path") == Some(node)
                        }) =>
                {
                    vec![path_parts(node, file.source)]
                }
                _ => continue,
            };
            let mut inline: Vec<_> = ancestors(node)
                .filter(|parent| parent.kind() == "mod_item")
                .filter_map(|parent| parent.child_by_field_name("name"))
                .map(|name| text(name, file.source))
                .collect();
            inline.reverse();
            let module: Vec<_> = file_module.iter().copied().chain(inline).collect();
            let Some(own) = module.first().copied() else { continue };
            let Some(own_rank) = rank(own) else { continue };
            for path in paths {
                if let Some(target) = resolve_layer(&path, &module) {
                    if rank(target).is_some_and(|target_rank| target_rank > own_rank) {
                        report.push(Diagnostic::at(
                            file.path,
                            node,
                            "layer-direction",
                            format!(
                                "layer `{own}` depends on higher layer `{target}` via `{}`",
                                path.join("::")
                            ),
                        ));
                    }
                }
            }
        }
    }
}

fn file_module(path: &Path) -> Vec<&str> {
    let mut module: Vec<_> = path
        .parent()
        .into_iter()
        .flat_map(Path::iter)
        .filter_map(|part| part.to_str())
        .collect();
    if let Some(stem) = path.file_stem().and_then(|name| name.to_str()) {
        if stem != "mod" && !(module.is_empty() && matches!(stem, "lib" | "main")) {
            module.push(stem);
        }
    }
    module
}

fn resolve_layer<'a>(path: &[&'a str], module: &[&'a str]) -> Option<&'a str> {
    let (first, rest) = path.split_first()?;
    let mut base = match *first {
        "crate" => Vec::new(),
        "self" => module.to_vec(),
        "super" => module.split_last()?.1.to_vec(),
        _ => return None,
    };
    let mut rest = rest.iter().copied();
    let next = loop {
        match rest.next() {
            Some("super") => { base.pop()?; }
            next => break next,
        }
    };
    base.first().copied().or(next)
}
