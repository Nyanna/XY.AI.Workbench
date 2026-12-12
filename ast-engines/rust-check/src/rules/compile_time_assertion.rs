use tree_sitter::Node;
use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{ancestors, nodes, text};
use crate::config::below_directory;
pub(crate) struct CompileTimeAssertion;
impl Rule for CompileTimeAssertion {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let is_test = ["test", "tests"]
            .into_iter()
            .any(|directory| below_directory(file.project_relative, directory));
        for node in nodes(file.root) {
            let violation = if matches!(
                node.kind(), "use_declaration" | "extern_crate_declaration"
            ) {
                !is_test
                    && nodes(node).any(|part| is_static_assertions(part, file.source))
            } else {
                is_compile_time_assertion(node, file.source)
                    && !(is_test && in_function_body(node))
            };
            if violation {
                report
                    .push(
                        Diagnostic::at(
                            file.path,
                            node,
                            "compile-time-assertion",
                            "put assertions only in test function bodies",
                        ),
                    );
            }
        }
    }
}
fn is_compile_time_assertion(node: Node<'_>, source: &str) -> bool {
    if is_anonymous_const(node, source) {
        return true;
    }
    if node.kind() != "macro_invocation" {
        return false;
    }
    let Some(path) = node.child_by_field_name("macro") else {
        return false;
    };
    if nodes(path).any(|part| is_static_assertions(part, source)) {
        return true;
    }
    let name = path.child_by_field_name("name").unwrap_or(path);
    match text(name, source) {
        "assert_cfg" | "assert_eq_align" | "assert_eq_size" | "assert_eq_size_ptr"
        | "assert_eq_size_val" | "assert_fields" | "assert_impl_all" | "assert_impl_any"
        | "assert_impl_one" | "assert_not_impl_all" | "assert_not_impl_any"
        | "assert_obj_safe" | "assert_trait_sub_all" | "assert_trait_super_all"
        | "assert_trait_super_any" | "assert_type_eq_all" | "assert_type_ne_all"
        | "const_assert" | "const_assert_eq" | "const_assert_ne" => true,
        "assert" | "assert_eq" | "assert_ne" | "assert_matches" | "debug_assert"
        | "debug_assert_eq" | "debug_assert_ne" => {
            let mut in_const = false;
            for parent in ancestors(node) {
                match parent.kind() {
                    "function_item" | "closure_expression" => break,
                    "const_item" if is_anonymous_const(parent, source) => return false,
                    "const_item" | "const_block" | "static_item" => in_const = true,
                    _ => {}
                }
            }
            in_const
        }
        _ => false,
    }
}
fn is_anonymous_const(node: Node<'_>, source: &str) -> bool {
    node.kind() == "const_item"
        && node.child_by_field_name("name").is_some_and(|name| text(name, source) == "_")
}
fn is_static_assertions(node: Node<'_>, source: &str) -> bool {
    node.kind() == "identifier"
        && matches!(text(node, source), "static_assertions" | "r#static_assertions")
}
fn in_function_body(node: Node<'_>) -> bool {
    ancestors(node)
        .any(|parent| {
            parent
                .parent()
                .is_some_and(|function| {
                    function.kind() == "function_item"
                        && function.child_by_field_name("body") == Some(parent)
                })
        })
}
