use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
pub(crate) struct FileName;
impl Rule for FileName {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        if file.config.is_test_path(file.relative) {
            return;
        }
        let stem = file
            .relative
            .file_stem()
            .and_then(|part| part.to_str())
            .unwrap_or_default();
        if file.config.forbidden_file_stems.iter().any(|name| name == stem) {
            report
                .push(
                    Diagnostic::file(
                        file.path,
                        "file-name",
                        format!("forbidden generic file stem `{stem}`, use a semantik name instead"),
                    ),
                );
        }
    }
}
