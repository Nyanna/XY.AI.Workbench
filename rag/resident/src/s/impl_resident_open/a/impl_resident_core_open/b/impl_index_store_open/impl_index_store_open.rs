use crate::a::checksum_fn::ChecksumFn;
use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::f::index_saver::IndexSaver;
use crate::g::index_store::IndexStore;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::open_error::OpenError;
use crate::a::open_options::OpenOptionsOpen;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use crate::a::resident_error::ResidentError;
use crate::c::save_config::SaveConfig;
use crate::f::store_source::StoreSource;
use crate::d::compute_checksum_parts::compute_checksum_parts;
use parking_lot::Mutex;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::fs;
use std::option::Option::None;
use std::option::Option::Some;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::a::resident_error::ResidentError::Config;
use crate::a::resident_error::ResidentError::Index;
use crate::a::resident_error::ResidentError::Io;
use std::fs::create_dir_all;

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
        let checksum: ChecksumFn = Arc::new(compute_checksum_parts);
        let decoder = Arc::new(ParquetDecoder::new(header.clone(), checksum));
        let checksums = Arc::new(PayloadChecksums::new(Arc::clone(&decoder)));
        let file = if path.exists() {
            let file = LazyIndexFile::new(&path, decoder, OpenOptionsOpen::default());
            file.ensure_open()
                .map_err(|e| Index(format!("index {name}: {e}")))?;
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

pub(crate) const INDEX_ROW_GROUP_ROWS: usize = 4096;
