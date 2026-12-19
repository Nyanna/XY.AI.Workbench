use crate::a::index_id::IndexId;
use crate::a::resident_error::ResidentError;
use crate::b::index_header::IndexHeader;
use crate::c::save_config::{SaveConfig, INDEX_ROW_GROUP_ROWS};
use crate::f::index_saver::IndexSaver;
use crate::f::store_source::StoreSource;
use crate::g::index_store::IndexStore;
use crate::g::open_entry_store::open_entry_store;
use parking_lot::Mutex;
use std::path::Path;
use std::sync::Arc;
use crate::g::index_store::IndexPersistence;
impl IndexStore {
    pub(crate) fn open_path(
        path: &Path,
        header: &IndexHeader,
    ) -> Result<Self, ResidentError> {
        Self::open_target(path, header, true)
    }
    pub(crate) fn open_target(
        path: &Path,
        header: &IndexHeader,
        must_exist: bool,
    ) -> Result<Self, ResidentError> {
        let store = open_entry_store(path, header, must_exist)?;
        let saver = IndexSaver::new(
            SaveConfig {
                path: path.to_path_buf(),
                header: header.clone(),
                row_group_rows: INDEX_ROW_GROUP_ROWS,
            },
            Arc::new(StoreSource::new(Arc::clone(&store))),
        );
        Ok(Self {
            id: IndexId(path.display().to_string()),
            store,
            saver,
            ingest: Mutex::new(()),
            persistence: Mutex::new(IndexPersistence::for_path(path)),
        })
    }
}
