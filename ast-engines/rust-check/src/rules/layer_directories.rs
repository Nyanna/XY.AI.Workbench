use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceRoot};

pub(crate) struct LayerDirectories;

impl Rule for LayerDirectories {
    fn check_source_root(&self, root: &SourceRoot<'_>, report: &mut Vec<Diagnostic>) {
        let Some(layers) = &root.config.layers else { return };
        if !layers.contiguous_directories {
            return;
        }
        let present = layers.present_directories(root.path);
        if present.is_empty()
            || !present.iter().copied().eq(layers.ordered.iter().map(String::as_str).take(present.len()))
        {
            report.push(Diagnostic::file(
                root.path,
                "layer-directories",
                "layer directories must form a non-empty prefix of layers.ordered",
            ));
        }
    }
}
