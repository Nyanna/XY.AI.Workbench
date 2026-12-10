use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::b::payload_index::PayloadIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp_counter::StampCounter;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
use crate::d::encode_meta_parts::encode_meta_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::open_parquet::openParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_temp_parquet::write_tempParquet;
use std::default::Default;
use std::ops::Deref;
use std::option::Option::Some;

#[test]
fn lazy_index_file_reads_decoded_rows() {
    let data = rows(9);
    let path = write_tempParquet("read", &write_fileParquet(30, &data, 4));
    for use_mmap in [true, false] {
        for verify in [true, false] {
            let file = openParquet(&path, decoder(), use_mmap, verify);
            file.ensure_open().unwrap();
            for row in &data {
                let payload = file.read(EntryId(row.id));
                assert_eq!(&* payload.vector, row.vector_bytes().as_slice());
                assert_eq!(
                    &* payload.meta, encode_meta_parts(& row.file, row.start, row.end)
                    .as_slice()
                );
                assert_eq!(&* file.read_vector(EntryId(row.id)), &* payload.vector);
                assert_eq!(&* file.read_meta(EntryId(row.id)).unwrap(), &* payload.meta);
            }
            assert!(file.read_meta(EntryId(5)).is_none());
            assert_eq!(file.read(EntryId(5)), PayloadIndex::default());
            assert_eq!(file.stamp_counter().unwrap().max_raw(), Some(30));
        }
    }
    let _ = std::fs::remove_file(path);
}
