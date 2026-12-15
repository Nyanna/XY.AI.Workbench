use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::a::key_model_id::KEY_MODEL_ID;
use crate::e::load_header::a::check_column_schema::check_column_schema;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::schema_with::schema_with;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use std::clone::Clone;
use std::string::String;
use std::string::ToString;
use arrow::datatypes::DataType::UInt64;
use crate::b::format_error::FormatError::TokenizerDefinition;
use std::error::Error;

#[test]
fn display_names_all_details() {
    let expected = headerIndex();
    let mut file = expected.clone();
    file.model_id = "other".to_string();
    file.dimension = 7;
    let text = file.check_binding(&expected).unwrap_err().to_string();
    assert!(text.contains(KEY_MODEL_ID) && text.contains("other"));
    assert!(text.contains(KEY_DIMENSION) && text.contains('7'));
    assert!(text.contains(& expected.model_id));
    let schema_err = check_column_schema(
            &schema_with(0, Field::new("x", UInt64, false)),
            4,
        )
        .unwrap_err()
        .to_string();
    assert!(schema_err.contains("entry_id") && schema_err.contains("x: UInt64"));
    let tok = TokenizerDefinition("boom".to_string()).to_string();
    assert!(tok.contains("boom"));
    let _: &dyn Error = &TokenizerDefinition(String::new());
}
