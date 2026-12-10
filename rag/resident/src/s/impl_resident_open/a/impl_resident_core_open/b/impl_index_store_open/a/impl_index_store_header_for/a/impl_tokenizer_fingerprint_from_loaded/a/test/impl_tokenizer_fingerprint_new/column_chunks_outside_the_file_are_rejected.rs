use crate::a::col_vector::COL_VECTOR;
use crate::c::decode_error::DecodeError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::assert_data::assert_data;
use crate::d::open_reader::a::chunk_ranges::chunk_ranges;
use crate::d::load_metadata::load_metadata;
use crate::d::root_indices::root_indices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;

#[test]
fn column_chunks_outside_the_file_are_rejected() {
    let bytes = write_fileParquet(4, &rows(4), 8);
    let meta = load_metadata(&bytes).unwrap();
    let roots = root_indices(&meta, &[COL_VECTOR]).unwrap();
    assert_data(chunk_ranges(meta.metadata(), &[0], &roots, 10));
    assert_data(chunk_ranges(meta.metadata(), &[5], &roots, bytes.len() as u64));
}
