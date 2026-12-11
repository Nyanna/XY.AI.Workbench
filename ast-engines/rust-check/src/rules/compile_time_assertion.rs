use tree_sitter::Node;
use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{nodes, text};
pub(crate) struct CompileTimeAssertion;
impl Rule for CompileTimeAssertion {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        if !file.config.no_compile_time_assertions
            || file.config.is_test_path(file.relative)
        {
            return;
        }
        for node in nodes(file.root)
            .filter(|node| is_compile_time_assertion(*node, file.source))
        {
            report
                .push(
                    Diagnostic::at(
                        file.path,
                        node,
                        "compile-time-assertion",
                        "move the compile-time assertion to tests",
                    ),
                );
        }
    }
}
fn is_compile_time_assertion(node: Node<'_>, source: &str) -> bool {
    match node.kind() {
        "const_item" => {
            node.child_by_field_name("name")
                .is_some_and(|name| text(name, source) == "_")
        }
        "identifier" => text(node, source) == "static_assertions",
        "macro_invocation" => {
            let Some(name) = node
                .child_by_field_name("macro")
                .or_else(|| node.named_child(0)) else {
                return false;
            };
            let name = name.child_by_field_name("name").unwrap_or(name);
            matches!(
                text(name, source), "assert_impl_all" | "assert_impl_any" |
                "assert_impl_one" | "assert_not_impl_all" | "assert_not_impl_any" |
                "assert_obj_safe" | "assert_eq_size" | "assert_eq_align" |
                "assert_fields" | "const_assert" | "const_assert_eq" | "const_assert_ne"
            )
        }
        _ => false,
    }
}
