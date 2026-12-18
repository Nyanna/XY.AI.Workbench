use crate::b::index_header::IndexHeader;
use std::clone::Clone;
use std::path::PathBuf;
#[derive(Debug, Clone)]
pub(crate) struct SaveConfig {
    pub(crate) path: PathBuf,
    pub(crate) header: IndexHeader,
    pub(crate) row_group_rows: usize,
}
pub(crate) const INDEX_ROW_GROUP_ROWS: usize = 4096;
