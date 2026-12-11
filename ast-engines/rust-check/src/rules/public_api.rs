use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{children, nodes, production_nodes, text};

pub(crate) struct PublicApi;

impl Rule for PublicApi {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let config = file.config;
        if (config.forbidden_public_types.is_empty() && !config.forbid_public_raw_pointers)
            || config.is_test_path(file.relative)
            || config.public_api_exceptions.iter().any(|path| path == file.relative)
        {
            return;
        }
        for function in production_nodes(file.root, file.source)
            .filter(|node| matches!(node.kind(), "function_item" | "function_signature_item"))
        {
            let items = children(function);
            if !items.iter().any(|child| {
                child.kind() == "visibility_modifier" && text(*child, file.source) == "pub"
            }) {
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
                let spelling = text(node, file.source);
                if config.forbid_public_raw_pointers && node.kind() == "pointer_type" {
                    report.push(Diagnostic::at(
                        file.path,
                        node,
                        "public-api",
                        "raw pointer in public function signature",
                    ));
                } else if matches!(node.kind(), "type_identifier" | "primitive_type")
                    && config.forbidden_public_types.iter().any(|name| name == spelling)
                {
                    report.push(Diagnostic::at(
                        file.path,
                        node,
                        "public-api",
                        format!("forbidden type `{spelling}` in public function signature"),
                    ));
                }
            }
        }
    }
}
