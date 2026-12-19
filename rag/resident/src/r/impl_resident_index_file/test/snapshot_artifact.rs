use std::path::Path;
use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Index;
use crate::b::index_header::IndexHeader;
use crate::d::snapshot::Snapshot;
use crate::c::save_config::{SaveConfig, INDEX_ROW_GROUP_ROWS};
use crate::h::impl_index_store_save::b::impl_index_saver_save::a::impl_index_saver_save_with::a::impl_index_saver_persist::impl_index_saver_persist::persist_snapshot;
use crate::h::impl_index_store_save::b::impl_index_saver_save::impl_index_saver_save::sync_directory;
pub(crate) struct SnapshotArtifact {
    pub(crate) header: IndexHeader,
    pub(crate) snapshot: Snapshot,
}
impl SnapshotArtifact {
    pub(crate) fn write_parquet(&self, destination: &Path) -> Result<(), ResidentError> {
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
#[path = "file_index_result.rs"]
mod round_trip;
