use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Index;
use crate::b::index_header::IndexHeader;
use crate::c::save_config::SaveConfig;
use crate::d::snapshot::Snapshot;
use crate::h::impl_index_store_save::b::impl_index_saver_save::a::impl_index_saver_save_with::a::impl_index_saver_persist::impl_index_saver_persist::persist_snapshot;
use crate::h::impl_index_store_save::b::impl_index_saver_save::impl_index_saver_save::sync_directory;
use crate::c::save_config::INDEX_ROW_GROUP_ROWS;
use std::path::Path;
/// The complete in-memory index of one source file.
#[derive(Debug)]
pub struct FileIndexResult {
    pub(super) header: IndexHeader,
    pub(super) snapshot: Snapshot,
}
impl FileIndexResult {
    pub fn chunk_count(&self) -> usize {
        self.snapshot.entries.len()
    }
    /// Writes to the exact path supplied by the caller, using a sibling `.tmp` file.
    /// The parent must exist. Callers must serialize writes to the same destination.
    pub fn write_parquet(&self, destination: &Path) -> Result<(), ResidentError> {
        let config = SaveConfig {
            path: destination.to_path_buf(),
            header: self.header.clone(),
            row_group_rows: INDEX_ROW_GROUP_ROWS,
        };
        persist_snapshot(&config, &self.snapshot, &sync_directory)
            .map(|_| ())
            .map_err(|error| Index(format!("{}: {error}", destination.display())))
    }
}
#[cfg(test)]
#[path = "test/file_index_result.rs"]
mod tests;
