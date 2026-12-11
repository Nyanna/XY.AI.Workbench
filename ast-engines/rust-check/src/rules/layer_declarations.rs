use std::collections::BTreeSet;
use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile, SourceRoot};
use crate::syntax::{children, external_module, text};
pub(crate) struct LayerDeclarations;
impl Rule for LayerDeclarations {
    fn check_source_root(&self, root: &SourceRoot<'_>, report: &mut Vec<Diagnostic>) {
        let Some(layers) = root.layers else { return };
        let entry = root.path.join(layers.entry_file);
        if !root.files.contains(&entry) {
            report
                .push(
                    Diagnostic::file(
                        &entry,
                        "layer-declarations",
                        "layer entry file is missing",
                    ),
                );
        }
    }
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let Some(layers) = file.layers else { return };
        if layers.entry_file != file.relative {
            return;
        }
        let declared: BTreeSet<_> = children(file.root)
            .into_iter()
            .filter(|node| external_module(*node))
            .filter_map(|node| node.child_by_field_name("name"))
            .map(|name| text(name, file.source))
            .collect();
        for &layer in &layers.present {
            if !declared.contains(layer) {
                report
                    .push(
                        Diagnostic::file(
                            file.path,
                            "layer-declarations",
                            format!(
                                "missing external module declaration for layer `{layer}`"
                            ),
                        ),
                    );
            }
        }
    }
}
