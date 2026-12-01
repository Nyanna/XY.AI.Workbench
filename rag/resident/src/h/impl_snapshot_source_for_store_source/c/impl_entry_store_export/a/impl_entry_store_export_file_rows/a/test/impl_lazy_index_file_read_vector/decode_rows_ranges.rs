use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::check_range_parquet::check_rangeParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_file_parquet::write_fileParquet;

#[test]
fn decode_rows_ranges() {
    let data = rows(10);
    let bytes = write_fileParquet(10, &data, 4);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    assert_eq!(info.row_groups, 3);
    for (lo, hi) in [
        (1, 3),
        (2, 6),
        (0, 10),
        (0, 1),
        (9, 10),
        (4, 8),
        (7, 9),
        (3, 4),
        (4, 5),
        (8, 10),
    ] {
        check_rangeParquet(&d, &bytes, &info, &data, lo, hi);
    }
}
