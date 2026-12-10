use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::a::shared_bytes::SharedBytes;
use crate::d::encode_meta_parts::encode_meta_parts;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::Index;

pub(crate) fn check_rangeParquet(
    d: &ParquetDecoder,
    bytes: &[u8],
    info: &FileInfo,
    data: &[Row],
    lo: u64,
    hi: u64,
) {
    let batch = d.decode_rows(bytes, info, lo, hi).unwrap();
    assert_eq!(batch.vectors.len() as u64, hi - lo, "{lo}..{hi}");
    assert_eq!(batch.metas.len() as u64, hi - lo);
    for (i, row) in data[lo as usize..hi as usize].iter().enumerate() {
        assert_eq!(&* batch.vectors[i], row.vector_bytes().as_slice());
        assert_eq!(
            &* batch.metas[i], encode_meta_parts(& row.file, row.start, row.end)
            .as_slice()
        );
    }
}
