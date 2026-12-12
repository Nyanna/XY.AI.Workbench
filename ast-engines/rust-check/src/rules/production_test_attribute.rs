use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{children, is_comment, nodes, text};
pub(crate) struct ProductionTestAttribute;
impl Rule for ProductionTestAttribute {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        if file.config.is_test_path(file.project_relative) {
            return;
        }
        for node in nodes(file.root).filter(|node| node.kind() == "attribute_item") {
            let Some(attribute) = children(node)
                .into_iter()
                .find(|child| child.kind() == "attribute") else {
                continue;
            };
            let parts: Vec<_> = children(attribute)
                .into_iter()
                .filter(|child| !is_comment(*child))
                .collect();
            if matches!(
                parts.as_slice(), [name] if text(* name, file.source) == "test"
            ) {
                report
                    .push(
                        Diagnostic::at(
                            file.path,
                            node,
                            "production-test-attribute",
                            "#[test] is only allowed in `test` subdirectories",
                        ),
                    );
            }
        }
    }
}
#[cfg(test)]
#[path = "test/production_test_attribute.rs"]
mod tests;
