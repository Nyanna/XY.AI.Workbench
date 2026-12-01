use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::header_index_save::headerIndexSave;
use crate::a::open_options::OpenOptions as ReadOptions;
use std::default::Default;
use std::sync::Arc;

pub(crate) fn reader() -> (Arc<ParquetDecoder>, ReadOptions) {
    let decoder = Arc::new(
        ParquetDecoder::new(headerIndexSave(), Arc::new(compute_checksum_parts)),
    );
    let options = ReadOptions {
        verify: true,
        ..ReadOptions::default()
    };
    (decoder, options)
}
