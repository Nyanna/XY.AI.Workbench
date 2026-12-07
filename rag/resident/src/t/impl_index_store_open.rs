use crate::a::checksum_fn::ChecksumFn;
use crate::a::index_id::IndexId;
use crate::a::open_options::OpenOptions;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::c::save_config::SaveConfig;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::d::payload_checksums::PayloadChecksums;
use crate::e::entry_store::EntryStore;
use crate::f::index_saver::IndexSaver;
use crate::f::store_source::StoreSource;
use crate::t::index_row_group_rows::INDEX_ROW_GROUP_ROWS;
use crate::t::index_store::IndexStore;
use crate::t::resident_error::ResidentError;
use std::borrow::ToOwned;
use std::fs;
use std::path::Path;
use std::result::Result;
use std::sync::Arc;
impl IndexStore {
    /// Opens `<dir>/<name>.parquet`, or starts an empty index that is written there on save.
    /// An existing file is verified and must carry the header of `descriptor`.
    pub(crate) fn open(
        dir: &Path,
        name: &str,
        descriptor: &ModelDescriptor,
    ) -> Result<IndexStore, ResidentError> {
        if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
            return Err(ResidentError::Config(format!("invalid index name {name:?}")));
        }
        fs::create_dir_all(dir)
            .map_err(|source| ResidentError::Io {
                path: dir.to_path_buf(),
                source,
            })?;
        let path = dir.join(format!("{name}.parquet"));
        let header = IndexStore::header_for(descriptor)?;
        let checksum: ChecksumFn = Arc::new(compute_checksum_parts);
        let decoder = Arc::new(ParquetDecoder::new(header.clone(), checksum));
        let checksums = Arc::new(PayloadChecksums::new(Arc::clone(&decoder)));
        let file = if path.exists() {
            let file = LazyIndexFile::new(&path, decoder, OpenOptions::default());
            file.ensure_open()
                .map_err(|e| ResidentError::Index(format!("index {name}: {e}")))?;
            Some(Arc::new(file))
        } else {
            None
        };
        let store = Arc::new(EntryStore::new(header.clone(), file, checksums));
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
        })
    }
}
#[cfg(test)]
#[path = "test/impl_index_store_open.rs"]
mod tests;
use parking_lot::Mutex;
