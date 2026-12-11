use std::error::Error;
use std::path::{Component, Path};
use crate::config::{below_directory, Config};
use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{external_module, is_test_cfg, nodes};
pub(crate) struct TestModuleFooter;
impl Rule for TestModuleFooter {
    fn validate(&self, config: &Config) -> Result<(), Box<dyn Error>> {
        if let Some(directory) = config.cfg_test_directory.as_deref() {
            let mut components = Path::new(directory).components();
            if !matches!(
                components.next(), Some(Component::Normal(name)) if name == directory
            ) || components.next().is_some()
            {
                return Err("cfg_test_directory must be a single directory name".into());
            }
        }
        Ok(())
    }
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let Some(directory) = file.config.cfg_test_directory.as_deref() else {
            return;
        };
        if below_directory(file.relative, directory) {
            return;
        }
        let Some(file_name) = file.path.file_name() else {
            return;
        };
        let test_path = format!("{directory}/{}", file_name.to_string_lossy());
        let has_test_file = file
            .path
            .with_file_name(directory)
            .join(file_name)
            .is_file();
        let mut attributes = nodes(file.root)
            .filter(|node| is_test_cfg(*node, file.source));
        let first = attributes.next();
        if first.is_none() && !has_test_file {
            return;
        }
        let count = usize::from(first.is_some()) + attributes.count();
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
        if count != 1 || !has_test_file || !has_footer {
            let reason = format!(
                "expected one #[cfg(test)] on the final `mod tests;` for an existing `{test_path}`; found {count} test cfg attribute(s)"
            );
            report
                .push(
                    match first {
                        Some(attribute) => {
                            Diagnostic::at(
                                file.path,
                                attribute,
                                "test-module-footer",
                                reason,
                            )
                        }
                        None => Diagnostic::file(file.path, "test-module-footer", reason),
                    },
                );
        }
    }
}
