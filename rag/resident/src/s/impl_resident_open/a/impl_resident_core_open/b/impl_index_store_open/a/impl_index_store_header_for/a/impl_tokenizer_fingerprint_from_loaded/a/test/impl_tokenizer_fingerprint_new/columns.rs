use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use arrow::array::ArrayRef;
use arrow::array::BinaryArray;
use arrow::array::FixedSizeListArray;
use arrow::array::Float16Array;
use arrow::array::StringArray;
use arrow::array::UInt64Array;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use half::f16;
use std::convert::From;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::None;
use std::sync::Arc;
use std::vec::Vec;
use arrow::datatypes::DataType::Float16;

pub(crate) fn columns(rows: &[Row], dim: usize) -> Vec<ArrayRef> {
    let flat: Vec<f16> = rows
        .iter()
        .flat_map(|r| r.vector.iter().map(|b| f16::from_bits(*b)))
        .collect();
    let item = Field::new("item", Float16, false);
    let list = FixedSizeListArray::try_new(
            Arc::new(item),
            dim as i32,
            Arc::new(Float16Array::from(flat)),
            None,
        )
        .unwrap();
    vec![
        Arc::new(UInt64Array::from_iter_values(rows.iter().map(| r | r.id))),
        Arc::new(UInt64Array::from_iter_values(rows.iter().map(| r | r.stamp))),
        Arc::new(list), Arc::new(StringArray::from_iter_values(rows.iter().map(| r | r
        .file.as_str()))), Arc::new(UInt64Array::from_iter_values(rows.iter().map(| r | r
        .start))), Arc::new(UInt64Array::from_iter_values(rows.iter().map(| r | r.end))),
        Arc::new(UInt64Array::from_iter_values(rows.iter().map(| r | r
        .stored_checksum()))), Arc::new(BinaryArray::from_iter_values(rows.iter().map(| _
        | <& [u8] >::default()))),
    ]
}
