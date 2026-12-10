use crate::a::col_change_stamp::COL_CHANGE_STAMP;
use crate::a::col_entry_id::COL_ENTRY_ID;
use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::root_target_file::ROOT_TARGET_FILE;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::root_vector::ROOT_VECTOR;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::chunk::chunk;
use crate::d::open_reader::a::chunk_ranges::chunk_ranges;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::corrupt_chunk::corrupt_chunk;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
use crate::d::load_metadata::load_metadata;
use crate::d::root_indices::root_indices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn ids_and_stamps_never_read_the_vector_chunks() {
    let data = rows(7);
    let mut bytes = write_fileParquet(7, &data, 3);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    let meta = load_metadata(&bytes).unwrap();
    let roots = root_indices(&meta, &[COL_ENTRY_ID, COL_CHANGE_STAMP]).unwrap();
    let groups: Vec<usize> = (0..info.row_groups).collect();
    let planned = chunk_ranges(meta.metadata(), &groups, &roots, bytes.len() as u64)
        .unwrap();
    assert_eq!(planned.len(), 2 * info.row_groups);
    for group in 0..info.row_groups {
        let vector = chunk(&bytes, group, ROOT_VECTOR);
        for r in &planned {
            assert!(r.end as usize <= vector.start || r.start as usize >= vector.end);
        }
    }
    for group in 0..info.row_groups {
        corrupt_chunk(&mut bytes, group, ROOT_VECTOR);
        corrupt_chunk(&mut bytes, group, ROOT_TARGET_FILE);
    }
    let pairs = d.read_ids_stamps(&bytes, &info).unwrap();
    assert_eq!(pairs.len(), 7);
    assert_eq!(pairs[3], (40, 4));
    assert_eq!(d.read_stored_checksums(& bytes).unwrap().len(), 7);
}
