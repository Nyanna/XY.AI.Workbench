use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_file_parquet::write_fileParquet;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn decoder_is_deterministic_and_parallel() {
    let bytes = write_fileParquet(8, &rows(8), 3);
    let d = Arc::new(decoder());
    let info = d.read_info(&bytes).unwrap();
    let first = d.decode_rows(&bytes, &info, 0, 8).unwrap();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope
                .spawn(|| {
                    let again = d.decode_rows(&bytes, &info, 0, 8).unwrap();
                    assert_eq!(
                        again.vectors.iter().map(| v | v.to_vec()).collect::< Vec < _ >>
                        (), first.vectors.iter().map(| v | v.to_vec()).collect::< Vec < _
                        >> ()
                    );
                    assert!(d.verify(& bytes, & info).is_ok());
                });
        }
    });
    assert_eq!(d.expected(), & headerParquet(0));
}
