use crate::a::checksum_fn::ChecksumFn;
use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::f::index_saver::IndexSaver;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use crate::c::save_config::SaveConfig;
use crate::g::impl_index_saver_save::a::save_error::SaveError;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use crate::a::stamp::Stamp;
use crate::f::store_source::StoreSource;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;
use crate::c::encode_meta_parts::encode_meta_parts;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::f16_bytes::f16_bytes;
use std::clone::Clone;
use std::ops::Mul;
use std::option::Option::None;
use std::path::Path;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn write_index(path: &Path, header: &IndexHeader, rows: &[(u64, Vec<f32>)]) {
    let checksum: ChecksumFn = Arc::new(compute_checksum_parts);
    let decoder = Arc::new(ParquetDecoder::new(header.clone(), checksum));
    let store = Arc::new(
        EntryStore::new(header.clone(), None, Arc::new(PayloadChecksums::new(decoder))),
    );
    for (id, values) in rows {
        let meta = crate::c::encode_meta_parts::encode_meta_parts(
            &format!("f/{id}.txt"),
            id * 10,
            id * 10 + 5,
        );
        store.upsert(EntryId(*id), &f16_bytes(values), &meta).unwrap();
    }
    let saver = IndexSaver::new(
        SaveConfig {
            path: path.to_path_buf(),
            header: header.clone(),
            row_group_rows: 64,
        },
        Arc::new(StoreSource::new(store)),
    );
    saver.save().unwrap();
}
