use crate::c::decode_error::DecodeError;
use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn read_info_for_zero_rows() {
    let bytes = write_fileParquet(0, &[], 8);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    assert_eq!((info.rows, info.row_groups), (0, 0));
    assert_eq!(info.stored_max_stamp, Some(0));
    assert_eq!(d.read_ids_stamps(& bytes, & info), Ok(Vec::new()));
    assert!(d.verify(& bytes, & info).is_ok());
    assert!(d.decode_rows(& bytes, & info, 0, 0).unwrap().vectors.is_empty());
    assert_eq!(d.read_stored_checksums(& bytes), Ok(Vec::new()));
}
