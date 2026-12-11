use std::path::Path;

use tree_sitter::Node;

use crate::config::{below_directory, Config};
use crate::syntax::{children, is_attribute, is_comment, is_test_cfg, nodes, text};
use crate::Diagnostic;

pub(crate) fn external_module(node: Node<'_>) -> bool {
    node.kind() == "mod_item" && node.child_by_field_name("body").is_none()
}

pub(crate) fn check(
    config: &Config,
    file: &Path,
    relative: &Path,
    root: Node<'_>,
    source: &str,
    report: &mut Vec<Diagnostic>,
) {
    if let Some(directory) = config.cfg_test_directory.as_deref() {
        check_test_layout(directory, file, relative, root, source, report);
    }
    if config.is_test_path(relative) {
        return;
    }
    let stem = relative
        .file_stem()
        .and_then(|part| part.to_str())
        .unwrap_or_default();
    if config.forbidden_file_stems.iter().any(|name| name == stem) {
        report.push(Diagnostic::file(
            file,
            "file-name",
            format!("forbidden file stem `{stem}`"),
        ));
    }
    if config.declarations_only_in_non_leaf && (stem == "mod" || file.with_extension("").is_dir()) {
        for item in children(root)
            .into_iter()
            .filter(|item| !is_comment(*item) && !is_attribute(*item))
        {
            let is_reexport = item.kind() == "use_declaration"
                && children(item)
                    .iter()
                    .any(|child| child.kind() == "visibility_modifier");
            if !external_module(item) && !is_reexport {
                report.push(Diagnostic::at(
                    file,
                    item,
                    "non-leaf",
                    "only external module declarations and re-exports are allowed",
                ));
            }
        }
    }
    if config.no_compile_time_assertions {
        for node in nodes(root) {
            if is_compile_time_assertion(node, source) {
                report.push(Diagnostic::at(
                    file,
                    node,
                    "compile-time-assertion",
                    "move the compile-time assertion to tests",
                ));
            }
        }
    }
}

fn check_test_layout(
    directory: &str,
    file: &Path,
    relative: &Path,
    root: Node<'_>,
    source: &str,
    report: &mut Vec<Diagnostic>,
) {
    let mut attributes = nodes(root).filter(|node| is_test_cfg(*node, source));
    if below_directory(relative, directory) {
        for attribute in attributes {
            report.push(Diagnostic::at(
                file,
                attribute,
                "nested-test-cfg",
                format!("redundant test cfg under `{directory}/`"),
            ));
        }
        return;
    }

    let file_name = file.file_name().unwrap().to_string_lossy();
    let test_path = format!("{directory}/{file_name}");
    let has_test_file = file
        .with_file_name(directory)
        .join(file_name.as_ref())
        .is_file();
    let first = attributes.next();
    if first.is_none() && !has_test_file {
        return;
    }
    let count = usize::from(first.is_some()) + attributes.count();
    let path_attribute = format!("#[path = \"{test_path}\"]");
    let has_footer = source.trim_end().lines().rev().take(3).eq([
        "mod tests;",
        path_attribute.as_str(),
        "#[cfg(test)]",
    ]) && root
        .named_child(root.named_child_count().saturating_sub(1))
        .is_some_and(external_module);
    if count != 1 || !has_test_file || !has_footer {
        let reason = format!("expected one #[cfg(test)] on the final `mod tests;` for an existing `{test_path}`; found {count} test cfg attribute(s)");
        report.push(match first {
            Some(attribute) => Diagnostic::at(file, attribute, "test-module-footer", reason),
            None => Diagnostic::file(file, "test-module-footer", reason),
        });
    }
}

fn is_compile_time_assertion(node: Node<'_>, source: &str) -> bool {
    match node.kind() {
        "const_item" => node
            .child_by_field_name("name")
            .is_some_and(|name| text(name, source) == "_"),
        "identifier" => text(node, source) == "static_assertions",
        "macro_invocation" => {
            let Some(name) = node
                .child_by_field_name("macro")
                .or_else(|| node.named_child(0))
            else {
                return false;
            };
            let name = name.child_by_field_name("name").unwrap_or(name);
            matches!(
                text(name, source),
                "assert_impl_all"
                    | "assert_impl_any"
                    | "assert_impl_one"
                    | "assert_not_impl_all"
                    | "assert_not_impl_any"
                    | "assert_obj_safe"
                    | "assert_eq_size"
                    | "assert_eq_align"
                    | "assert_fields"
                    | "const_assert"
                    | "const_assert_eq"
                    | "const_assert_ne"
            )
        }
        _ => false,
    }
}
