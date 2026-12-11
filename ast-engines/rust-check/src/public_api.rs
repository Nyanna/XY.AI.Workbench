use std::path::Path;

use tree_sitter::Node;

use crate::config::Config;
use crate::syntax::{children, nodes, production_nodes, text};
use crate::Diagnostic;

pub(crate) fn check(
    config: &Config,
    file: &Path,
    relative: &Path,
    root: Node<'_>,
    source: &str,
    report: &mut Vec<Diagnostic>,
) {
    if (config.forbidden_public_types.is_empty() && !config.forbid_public_raw_pointers)
        || config.is_test_path(relative)
        || config
            .public_api_exceptions
            .iter()
            .any(|path| path == relative)
    {
        return;
    }
    for function in production_nodes(root, source)
        .filter(|node| matches!(node.kind(), "function_item" | "function_signature_item"))
    {
        let items = children(function);
        if !items
            .iter()
            .any(|child| child.kind() == "visibility_modifier" && text(*child, source) == "pub")
        {
            continue;
        }
        let end = function
            .child_by_field_name("body")
            .map_or(function.end_byte(), |body| body.start_byte());
        let signature = items
            .into_iter()
            .filter(|child| child.start_byte() < end)
            .flat_map(nodes);
        for node in signature {
            let spelling = text(node, source);
            if config.forbid_public_raw_pointers && node.kind() == "pointer_type" {
                report.push(Diagnostic::at(
                    file,
                    node,
                    "public-api",
                    "raw pointer in public function signature",
                ));
            } else if matches!(node.kind(), "type_identifier" | "primitive_type")
                && config
                    .forbidden_public_types
                    .iter()
                    .any(|name| name == spelling)
            {
                report.push(Diagnostic::at(
                    file,
                    node,
                    "public-api",
                    format!("forbidden type `{spelling}` in public function signature"),
                ));
            }
        }
    }
}
