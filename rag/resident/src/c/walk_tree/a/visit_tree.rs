use crate::a::resident_error::ResidentError;
use crate::a::source_file::SourceFile;
use crate::a::tree_filter::TreeFilter;
use crate::b::read_source::read_source;
use crate::b::visit_source_paths::visit_source_paths::visit_source_paths;
use std::ops::FnMut;
use std::option::Option::Some;
use std::path::Path;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

/// Visits readable text files and returns the number of skipped file candidates.
pub(crate) fn visit_tree(
    root: &Path,
    filter: &TreeFilter,
    mut visit: impl FnMut(SourceFile, String) -> Result<(), ResidentError>,
) -> Result<usize, ResidentError> {
    let mut unreadable = 0;
    let skipped = visit_source_paths(
        root,
        filter,
        |abs, rel| {
            if let Some((source, text)) = read_source(abs, rel, filter) {
                visit(source, text)?;
            } else {
                unreadable += 1;
            }
            Ok(())
        },
    )?;
    Ok(skipped + unreadable)
}
