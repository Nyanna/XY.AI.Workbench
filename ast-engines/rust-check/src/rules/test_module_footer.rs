use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{external_module, is_test_cfg, nodes};
use crate::config::below_directory;
pub(crate) struct TestModuleFooter;
impl Rule for TestModuleFooter {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let directory = &file.config.cfg_test_directory;
        if below_directory(file.relative, directory) {
            return;
        }
        let mut attributes = nodes(file.root)
            .filter(|node| is_test_cfg(*node, file.source));
        let Some(first) = attributes.next() else {
            return;
        };
        let Some(file_name) = file.path.file_name() else {
            return;
        };
        let test_path = format!("{directory}/{}", file_name.to_string_lossy());
        let count = 1 + attributes.count();
        let path_attribute = format!("#[path = \"{test_path}\"]");
        let has_footer = file
            .source
            .trim_end()
            .lines()
            .rev()
            .take(3)
            .eq(["mod tests;", path_attribute.as_str(), "#[cfg(test)]"])
            && file
                .root
                .named_child(file.root.named_child_count().saturating_sub(1))
                .is_some_and(external_module);
        if count != 1 || !has_footer {
            report
                .push(
                    Diagnostic::at(
                        file.path,
                        first,
                        "test-module-footer",
                        format!(
                            "expected one #[cfg(test)] in the final `mod tests;` footer with path `{test_path}`; found {count} test cfg attribute(s)"
                        ),
                    ),
                );
        }
    }
}
