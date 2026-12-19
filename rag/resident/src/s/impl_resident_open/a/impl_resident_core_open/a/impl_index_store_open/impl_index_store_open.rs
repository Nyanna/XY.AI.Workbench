use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::f::index_saver::IndexSaver;
use crate::g::index_store::IndexStore;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::open_error::OpenError;
use crate::a::resident_error::ResidentError;
use crate::c::save_config::SaveConfig;
use crate::f::store_source::StoreSource;
use crate::a::resident_error::ResidentError::Config;
use crate::a::resident_error::ResidentError::Index;
use crate::a::resident_error::ResidentError::Io;
use parking_lot::Mutex;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::fs::create_dir_all;
use std::option::Option::None;
use std::option::Option::Some;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::g::open_entry_store::open_entry_store;
use crate::c::save_config::INDEX_ROW_GROUP_ROWS;
use crate::g::index_store::IndexPersistence;
impl IndexStore {
    /// Opens `<dir>/<name>.parquet`, or starts an empty index that is written there on save.
    /// An existing file is verified and must carry the header of `descriptor`.
    pub(crate) fn open(
        dir: &Path,
        name: &str,
        descriptor: &ModelDescriptor,
    ) -> Result<IndexStore, ResidentError> {
        if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
            return Err(Config(format!("invalid index name {name:?}")));
        }
        create_dir_all(dir)
            .map_err(|source| Io {
                path: dir.to_path_buf(),
                source,
            })?;
        let path = dir.join(format!("{name}.parquet"));
        let header = IndexStore::header_for(descriptor)?;
        let store = open_entry_store(&path, &header, false)?;
        let persistence = Mutex::new(IndexPersistence::for_path(&path));
        let saver = IndexSaver::new(
            SaveConfig {
                path,
                header,
                row_group_rows: INDEX_ROW_GROUP_ROWS,
            },
            Arc::new(StoreSource::new(Arc::clone(&store))),
        );
        Ok(IndexStore {
            id: IndexId(name.to_owned()),
            store,
            saver,
            ingest: Mutex::new(()),
            persistence,
        })
    }
}
