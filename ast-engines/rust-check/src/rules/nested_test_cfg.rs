use crate::config::below_directory;
use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{is_test_cfg, nodes};
pub(crate) struct NestedTestCfg;
impl Rule for NestedTestCfg {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        let Some(directory) = file.config.cfg_test_directory.as_deref() else {
            return;
        };
        if !below_directory(file.relative, directory) {
            return;
        }
        for attribute in nodes(file.root).filter(|node| is_test_cfg(*node, file.source))
        {
            report
                .push(
                    Diagnostic::at(
                        file.path,
                        attribute,
                        "nested-test-cfg",
                        format!("redundant test cfg under `{directory}/`"),
                    ),
                );
        }
    }
}
