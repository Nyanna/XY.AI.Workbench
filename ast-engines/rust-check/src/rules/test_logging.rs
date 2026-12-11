use tree_sitter::Node;
use crate::config::below_directory;
use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{ancestors, children, is_comment, nodes, text};
pub(crate) struct TestLogging;
impl Rule for TestLogging {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        if ![file.relative, file.project_relative]
            .into_iter()
            .any(|path| {
                file.config.is_test_path(path) || below_directory(path, "test")
                    || below_directory(path, "tests")
            })
        {
            return;
        }
        for node in nodes(file.root).filter(|node| is_logging(*node, file.source)) {
            report
                .push(
                    Diagnostic::at(
                        file.path,
                        node,
                        "test-logging",
                        "assert on values or state instead of emitting or capturing logs in tests",
                    ),
                );
        }
    }
}
fn is_logging(node: Node<'_>, source: &str) -> bool {
    let name = match node.kind() {
        "macro_invocation" => node.child_by_field_name("macro"),
        "call_expression" => node.child_by_field_name("function"),
        "attribute" => children(node).into_iter().find(|child| !is_comment(*child)),
        "token_tree" if ancestors(node)
            .any(|parent| parent.kind() == "macro_invocation") => {
            return contains_logging_tokens(node, source);
        }
        _ => None,
    };
    let Some(name) = name else {
        return false;
    };
    let name = text(name.child_by_field_name("name").unwrap_or(name), source);
    match node.kind() {
        "macro_invocation" => is_logging_macro(name),
        "call_expression" => name == "logs_contain",
        "attribute" => name == "traced_test",
        _ => false,
    }
}
fn contains_logging_tokens(node: Node<'_>, source: &str) -> bool {
    let mut cursor = node.walk();
    let tokens: Vec<_> = node
        .children(&mut cursor)
        .filter(|child| !is_comment(*child))
        .collect();
    tokens
        .windows(2)
        .any(|pair| {
            text(pair[0], source) == "logs_contain" && pair[1].kind() == "token_tree"
                && text(pair[1], source).starts_with('(')
        })
        || tokens
            .windows(3)
            .any(|parts| {
                is_logging_macro(text(parts[0], source)) && parts[1].kind() == "!"
                    && parts[2].kind() == "token_tree"
            })
}
fn is_logging_macro(name: &str) -> bool {
    matches!(
        name, "print" | "println" | "eprint" | "eprintln" | "dbg" | "log" | "trace" |
        "debug" | "info" | "warn" | "error" | "event" | "span" | "trace_span" |
        "debug_span" | "info_span" | "warn_span" | "error_span"
    )
}
