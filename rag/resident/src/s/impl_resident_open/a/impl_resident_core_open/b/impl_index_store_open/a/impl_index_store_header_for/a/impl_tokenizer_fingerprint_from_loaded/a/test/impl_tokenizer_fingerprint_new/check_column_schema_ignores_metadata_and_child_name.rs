use crate::a::col_vector::COL_VECTOR;
use crate::b::format_error::FormatError;
use crate::e::load_header::a::check_column_schema::check_column_schema;
use crate::c::column_schema::column_schema;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::schema_with::schema_with;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use std::collections::HashMap;
use std::convert::From;
use std::string::ToString;
use std::sync::Arc;
use arrow::datatypes::DataType::FixedSizeList;
use arrow::datatypes::DataType::Float16;

#[test]
fn check_column_schema_ignores_metadata_and_child_name() {
    let base = column_schema(4).unwrap();
    let item = Field::new("other_name", Float16, false);
    let vector = Field::new(
            COL_VECTOR,
            FixedSizeList(Arc::new(item), 4),
            false,
        )
        .with_metadata(HashMap::from([("k".to_string(), "v".to_string())]));
    let found = schema_with(2, vector)
        .with_metadata(HashMap::from([("ARROW".to_string(), "x".to_string())]));
    assert_eq!(found.fields().len(), base.fields().len());
    check_column_schema(&found, 4).unwrap();
}
