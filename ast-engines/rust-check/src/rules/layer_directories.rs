use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceRoot};
pub(crate) struct LayerDirectories;
impl Rule for LayerDirectories {
    fn check_source_root(&self, root: &SourceRoot<'_>, report: &mut Vec<Diagnostic>) {
        let Some(layers) = root.layers else { return };
        if layers.present.is_empty() || !layers.ordered.starts_with(&layers.present) {
            report
                .push(
                    Diagnostic::file(
                        root.path,
                        "layer-directories",
                        "layer directories must form a non-empty prefix of the layer order",
                    ),
                );
        }
    }
}
