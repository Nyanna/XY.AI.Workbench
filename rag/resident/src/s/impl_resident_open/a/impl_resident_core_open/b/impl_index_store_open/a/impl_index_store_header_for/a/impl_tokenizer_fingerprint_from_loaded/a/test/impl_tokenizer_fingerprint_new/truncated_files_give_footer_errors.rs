use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::cmp::Ord;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn truncated_files_give_footer_errors() {
    let bytes = write_fileParquet(8, &rows(8), 3);
    let len = bytes.len();
    let step = len / 150 + 1;
    let lengths: Vec<usize> = (0..len.min(64))
        .chain((0..len).step_by(step))
        .chain(len.saturating_sub(64)..len)
        .collect();
    let d = decoder();
    for cut in lengths {
        let prefix = &bytes[..cut];
        assert!(
            matches!(d.read_header(prefix), Err(DecodeError::Footer(_))), "cut {cut}"
        );
        let text = d.read_info(prefix).unwrap_err();
        assert!(text.starts_with("unreadable file:"), "{text}");
    }
}
