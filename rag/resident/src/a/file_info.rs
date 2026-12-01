use std::clone::Clone;
use std::option::Option;
use std::string::String;

/// File information supplied by the format decoder, without vector data.
#[derive(Debug, Clone)]
pub(crate) struct FileInfo {
    pub(crate) schema_version: u32,
    pub(crate) model_id: String,
    pub(crate) model_revision: String,
    pub(crate) row_groups: usize,
    pub(crate) rows: u64,
    pub(crate) stored_max_stamp: Option<u64>,
}
