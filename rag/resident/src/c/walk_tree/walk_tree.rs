use crate::a::resident_error::ResidentError;
use crate::a::source_file::SourceFile;
use crate::a::tree_filter::TreeFilter;
use crate::c::walk_tree::a::visit_tree::visit_tree;
use std::path::Path;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn walk_tree(
    root: &Path,
    filter: &TreeFilter,
) -> Result<Vec<SourceFile>, ResidentError> {
    let mut files = Vec::new();
    visit_tree(
        root,
        filter,
        |file, _| {
            files.push(file);
            Ok(())
        },
    )?;
    Ok(files)
}

#[cfg(test)]
#[path = "test/walk_tree.rs"]
mod tests;
