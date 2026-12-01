use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::a::read_batch_rows::READ_BATCH_ROWS;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::check_range_parquet::check_rangeParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_file_parquet::write_fileParquet;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn decode_rows_spans_many_batches() {
    let n = (READ_BATCH_ROWS * 2 + 100) as u64;
    let data: Vec<Row> = (1..=n).map(|i| Row::new(i, i)).collect();
    let bytes = write_fileParquet(n, &data, 3000);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    check_rangeParquet(&d, &bytes, &info, &data, 2990, 6010);
    check_rangeParquet(&d, &bytes, &info, &data, 4090, 4100);
}
