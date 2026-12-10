use crate::a::d_type::DType;
use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use crate::a::stamp::Stamp;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::tokenizer_fp_algorithm::TOKENIZER_FP_ALGORITHM;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use crate::d::compute_checksum_parts::compute_checksum_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::meta_of::meta_of;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn entry_store_with(ids: &[u64]) -> Arc<EntryStore> {
    let mut header = IndexHeader::from_descriptor(
            &ModelDescriptor::e5_small_repo_default(DType::F16),
            "rev-1",
            TokenizerFingerprint::new(TOKENIZER_FP_ALGORITHM, 0x2a),
            "prep",
        )
        .unwrap();
    header.dimension = 4;
    let decoder = Arc::new(
        ParquetDecoder::new(header.clone(), Arc::new(compute_checksum_parts)),
    );
    let store = Arc::new(
        EntryStore::new(header, None, Arc::new(PayloadChecksums::new(decoder))),
    );
    for &i in ids {
        store.upsert(EntryId(i), &[i as u8; 8], &meta_of(i)).unwrap();
    }
    store
}
