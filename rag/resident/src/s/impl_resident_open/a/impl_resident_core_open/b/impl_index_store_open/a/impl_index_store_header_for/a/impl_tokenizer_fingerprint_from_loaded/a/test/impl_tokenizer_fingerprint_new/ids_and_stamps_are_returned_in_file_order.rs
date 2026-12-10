use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;

#[test]
fn ids_and_stamps_are_returned_in_file_order() {
    let data = vec![Row::new(50, 3), Row::new(7, 1), Row::new(90, 2), Row::new(20, 4)];
    let bytes = write_fileParquet(4, &data, 3);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    assert_eq!(
        d.read_ids_stamps(& bytes, & info).unwrap(), vec![(50, 3), (7, 1), (90, 2), (20,
        4)]
    );
}
