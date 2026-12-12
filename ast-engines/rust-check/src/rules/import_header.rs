use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{external_module, is_attribute, is_comment, nodes};

pub(crate) struct ImportHeader;

impl Rule for ImportHeader {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let mut in_header = true;
        for node in nodes(file.root).skip(1) {
            let at_file_scope = node.parent() == Some(file.root);
            if matches!(node.kind(), "use_declaration" | "extern_crate_declaration") {
                if !at_file_scope || !in_header {
                    report.push(Diagnostic::at(
                        file.path,
                        node,
                        "import-header",
                        "declare imports only in the file header",
                    ));
                }
            } else if at_file_scope
                && !is_comment(node)
                && !is_attribute(node)
                && !external_module(node)
                && node.kind() != "shebang"
            {
                in_header = false;
            }
        }
    }
}
