use std::path::{Path, PathBuf};

use tree_sitter::Node;

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Diagnostic {
    pub file: PathBuf,
    pub line: usize,
    pub rule: &'static str,
    pub message: String,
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
