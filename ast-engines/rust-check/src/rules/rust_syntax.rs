use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::nodes;
pub(crate) struct RustSyntax;
impl Rule for RustSyntax {
    fn check_invalid_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let error = nodes(file.root)
            .find(|node| node.is_error() || node.is_missing())
            .unwrap_or(file.root);
        report
            .push(
                Diagnostic::at(
                    file.path,
                    error,
                    "rust-syntax",
                    "Tree-sitter could not parse Rust source",
                ),
            );
    }
}
