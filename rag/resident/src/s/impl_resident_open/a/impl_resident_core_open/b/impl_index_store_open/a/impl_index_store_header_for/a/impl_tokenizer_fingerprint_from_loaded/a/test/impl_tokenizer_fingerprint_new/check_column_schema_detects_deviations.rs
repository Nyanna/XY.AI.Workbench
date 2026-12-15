use crate::a::col_entry_id::COL_ENTRY_ID;
use crate::a::col_target_file::COL_TARGET_FILE;
use crate::a::col_vector::COL_VECTOR;
use crate::b::format_error::FormatError;
use crate::e::load_header::a::check_column_schema::check_column_schema;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::schema_with::schema_with;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;
use std::ops::Fn;
use std::result::Result::Err;
use std::sync::Arc;
use std::vec::Vec;
use crate::b::format_error::FormatError::ColumnSchemaMismatch;

#[test]
fn check_column_schema_detects_deviations() {
    let item = |t: DataType, nullable: bool| Arc::new(Field::new("item", t, nullable));
    let cases: Vec<Schema> = vec![
        schema_with(0, Field::new(COL_ENTRY_ID, DataType::UInt32, false)), schema_with(0,
        Field::new(COL_ENTRY_ID, DataType::UInt64, true)), schema_with(0,
        Field::new("renamed", DataType::UInt64, false)), schema_with(3,
        Field::new(COL_TARGET_FILE, DataType::LargeUtf8, false)), schema_with(2,
        Field::new(COL_VECTOR, DataType::FixedSizeList(item(DataType::Float16, false),
        5), false,),), schema_with(2, Field::new(COL_VECTOR,
        DataType::FixedSizeList(item(DataType::Float32, false), 4), false,),),
        schema_with(2, Field::new(COL_VECTOR,
        DataType::FixedSizeList(item(DataType::Float16, true), 4), false,),),
        schema_with(2, Field::new(COL_VECTOR,
        DataType::FixedSizeList(item(DataType::Float16, false), 4), true,),),
        Schema::new(Vec::< Field >::new()),
    ];
    for found in &cases {
        match check_column_schema(found, 4) {
            Err(ColumnSchemaMismatch { expected, found: text }) => {
                assert!(expected.contains("entry_id: UInt64, nullable=false"));
                assert!(expected.contains("size=4"));
                assert_ne!(expected, text);
            }
            other => panic!("expected ColumnSchemaMismatch, got {other:?}"),
        }
    }
}
