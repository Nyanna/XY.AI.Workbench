#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::batch_rows_for_test::BATCH_ROWS_FOR_TEST;
use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::b::payload_index::PayloadIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::open_parquet::openParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_temp_parquet::write_tempParquet;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn lazy_index_file_crosses_batch_boundaries() {
    let n = (BATCH_ROWS_FOR_TEST + 904) as u64;
    let data: Vec<Row> = (0..n).map(|i| Row::new(i * 2 + 1, i + 1)).collect();
    let path = write_tempParquet("batches", &write_fileParquet(n, &data, 1000));
    let file = openParquet(&path, decoder(), true, true);
    file.ensure_open().unwrap();
    for i in [0usize, 4095, 4096, 4100, n as usize - 1] {
        let payload = file.read(EntryId(data[i].id));
        assert_eq!(&* payload.vector, data[i].vector_bytes().as_slice(), "row {i}");
    }
    let _ = std::fs::remove_file(path);
}
