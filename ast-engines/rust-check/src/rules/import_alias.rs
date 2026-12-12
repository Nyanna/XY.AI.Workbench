use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::imports::imports;
use crate::rule::{Rule, SourceFile};
use crate::syntax::nodes;

pub(crate) struct ImportAlias;

impl Rule for ImportAlias {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let config = file.config;
        if !config.no_alias_chains
            && config.forbidden_import_root.is_none()
            && config.forbidden_import_segment.is_none()
        {
            return;
        }
        let imports: Vec<_> = nodes(file.root)
            .filter(|node| node.kind() == "use_declaration")
            .flat_map(|node| imports(node, file.source))
            .collect();
        let aliases: BTreeSet<_> = imports
            .iter()
            .filter_map(|entry| entry.alias)
            .filter(|alias| *alias != "_")
            .collect();
        for entry in &imports {
            let first = entry.path[0];
            let message = if config
                .forbidden_import_root
                .as_ref()
                .is_some_and(|pattern| pattern.is_match(first))
            {
                format!("forbidden import root `{first}`")
            } else if config.no_alias_chains
                && entry.path.len() > 1
                && entry.alias.is_some()
                && aliases.contains(first)
            {
                format!("import alias defined through alias `{first}` are forbidden")
            } else if let Some(segment) = entry.path.iter().skip(1).find(|segment| {
                config
                    .forbidden_import_segment
                    .as_ref()
                    .is_some_and(|pattern| pattern.is_match(segment))
            }) {
                format!("forbidden import path segment `{segment}`")
            } else {
                continue;
            };
            report.push(Diagnostic::at(file.path, entry.node, "import-alias", message));
        }
    }
}
