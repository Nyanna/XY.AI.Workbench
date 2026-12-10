use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use crate::d::compute_checksum_parts::compute_checksum_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_entry::headerEntry;
use std::sync::Arc;

pub(crate) fn payload_checksums() -> PayloadChecksums {
    PayloadChecksums::new(
        Arc::new(ParquetDecoder::new(headerEntry(), Arc::new(compute_checksum_parts))),
    )
}
