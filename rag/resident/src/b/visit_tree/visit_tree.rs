use crate::a::resident_error::ResidentError::Io;
use std::fs::canonicalize;
use std::fs::read_dir;
use std::fs::symlink_metadata;
use std::io::Error;
use std::io::ErrorKind::InvalidInput;
use std::path::absolute as path_absolute;
use crate::a::resident_error::ResidentError;
use crate::a::source_file::SourceFile;
use crate::a::tree_filter::TreeFilter;
use crate::b::visit_tree::a::tree_walker::TreeWalker;
use std::collections::HashSet;
use std::ops::Fn;
use std::ops::FnMut;
use std::option::Option::Some;
use std::path::Path;
use std::path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

/// Visits readable text files and returns the number of skipped file candidates.
pub(crate) fn visit_tree(
    root: &Path,
    filter: &TreeFilter,
    mut visit: impl FnMut(SourceFile, String) -> Result<(), ResidentError>,
) -> Result<usize, ResidentError> {
    let root_error = |source| Io {
        path: root.to_path_buf(),
        source,
    };
    let absolute = path_absolute(root).map_err(root_error)?;
    let meta = symlink_metadata(&absolute).map_err(root_error)?;
    if !(meta.is_dir() || (meta.is_symlink() && filter.follow_symlinks)) {
        return Err(
            root_error(
                Error::new(InvalidInput, "expected a directory"),
            ),
        );
    }
    let dirs = read_dir(&absolute).map_err(root_error)?;
    let mut visited = HashSet::new();
    if filter.follow_symlinks {
        visited.insert(canonicalize(&absolute).map_err(root_error)?);
    }
    let mut walker = TreeWalker {
        filter,
        visited,
        skipped: 0,
        visit: &mut visit,
    };
    walker.directory(dirs, Path::new(""), Some(root))?;
    Ok(walker.skipped)
}
