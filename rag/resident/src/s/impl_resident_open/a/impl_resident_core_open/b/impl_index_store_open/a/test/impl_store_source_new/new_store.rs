use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use crate::d::compute_checksum_parts::compute_checksum_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::header_index_save::headerIndexSave;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn new_store() -> Arc<EntryStore> {
    let decoder = Arc::new(
        ParquetDecoder::new(headerIndexSave(), Arc::new(compute_checksum_parts)),
    );
    Arc::new(EntryStore::new(headerIndexSave(), None, Arc::new(PayloadChecksums::new(decoder))))
}
