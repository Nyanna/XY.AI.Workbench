use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{children, external_module, is_attribute, is_comment};
pub(crate) struct NonLeaf;
impl Rule for NonLeaf {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        if !file.config.declarations_only_in_non_leaf
            || file.config.is_test_path(file.relative)
            || !(file.path.file_stem().is_some_and(|stem| stem == "mod")
                || file.path.with_extension("").is_dir())
        {
            return;
        }
        for item in children(file.root)
            .into_iter()
            .filter(|item| !is_comment(*item) && !is_attribute(*item))
        {
            let is_reexport = item.kind() == "use_declaration"
                && children(item)
                    .iter()
                    .any(|child| child.kind() == "visibility_modifier");
            if !external_module(item) && !is_reexport {
                report
                    .push(
                        Diagnostic::at(
                            file.path,
                            item,
                            "non-leaf",
                            "only external module declarations and re-exports are allowed",
                        ),
                    );
            }
        }
    }
}
