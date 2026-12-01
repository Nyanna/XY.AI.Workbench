use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::header_entry::headerEntry;
use std::sync::Arc;

pub(crate) fn payload_checksums() -> PayloadChecksums {
    PayloadChecksums::new(
        Arc::new(ParquetDecoder::new(headerEntry(), Arc::new(compute_checksum_parts))),
    )
}
