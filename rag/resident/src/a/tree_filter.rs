use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TreeFilter {
    /// Lowercase file extensions without the leading dot. Empty allows all extensions.
    pub(crate) extensions: Vec<String>,
    pub(crate) max_file_bytes: u64,
    /// Directory names skipped at any depth.
    pub(crate) skip_dirs: Vec<String>,
    pub(crate) follow_symlinks: bool,
}

#[cfg(test)]
#[path = "test/tree_filter.rs"]
mod tests;
