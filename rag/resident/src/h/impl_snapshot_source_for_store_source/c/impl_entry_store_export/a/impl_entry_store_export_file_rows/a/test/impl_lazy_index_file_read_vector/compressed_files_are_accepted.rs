#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::dim_parquet::DIMParquet;
use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
use crate::a::shared_bytes::SharedBytes;
use crate::c::column_schema::column_schema;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::columns::columns;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_parts::write_parts;
use parquet::basic::Compression;
use std::ops::Deref;
use std::ops::Index;

#[test]
fn compressed_files_are_accepted() {
    let data = rows(6);
    let kv = headerParquet(6).to_kv();
    for compression in [Compression::SNAPPY, Compression::UNCOMPRESSED] {
        let bytes = write_parts(
            column_schema(DIMParquet).unwrap(),
            columns(&data, DIMParquet),
            &kv,
            4,
            compression,
        );
        let d = decoder();
        let info = d.read_info(&bytes).unwrap();
        d.verify(&bytes, &info).unwrap();
        let batch = d.decode_rows(&bytes, &info, 1, 6).unwrap();
        assert_eq!(&* batch.vectors[0], data[1].vector_bytes().as_slice());
    }
}
