use crate::c::decode_error::DecodeError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::assert_data::assert_data;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::verify_error_fn::verify_error;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;

#[test]
fn verify_rejects_inconsistent_data() {
    let mut unsorted = rows(4);
    unsorted.swap(1, 2);
    assert_data(Err::<(), _>(verify_error(&write_fileParquet(4, &unsorted, 8), 4)));
    let mut duplicate = rows(4);
    duplicate[2].id = duplicate[1].id;
    assert_data(Err::<(), _>(verify_error(&write_fileParquet(4, &duplicate, 3), 4)));
    let mut zero_stamp = rows(4);
    zero_stamp[1].stamp = 0;
    assert_data(Err::<(), _>(verify_error(&write_fileParquet(4, &zero_stamp, 8), 4)));
    let mut high_stamp = rows(4);
    high_stamp[3].stamp = 5;
    assert_data(Err::<(), _>(verify_error(&write_fileParquet(4, &high_stamp, 8), 4)));
    let bytes = write_fileParquet(4, &rows(4), 8);
    assert_data(Err::<(), _>(verify_error(&bytes, 5)));
    assert_data(Err::<(), _>(verify_error(&bytes, 3)));
}
