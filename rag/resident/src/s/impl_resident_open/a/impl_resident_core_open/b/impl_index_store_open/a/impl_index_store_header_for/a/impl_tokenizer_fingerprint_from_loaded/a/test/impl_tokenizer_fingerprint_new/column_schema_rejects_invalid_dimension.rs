use crate::b::format_error::FormatError;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::a::mismatch::Mismatch;
use crate::e::load_header::a::check_column_schema::check_column_schema;
use crate::c::column_schema::column_schema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::keys::keys;
use std::ops::Index;
use std::string::ToString;

#[test]
fn column_schema_rejects_invalid_dimension() {
    for dim in [0usize, i32::MAX as usize + 1, usize::MAX] {
        let m = incompatibleIndex(column_schema(dim));
        assert_eq!(keys(& m), [KEY_DIMENSION]);
        assert_eq!(m[0].found, dim.to_string());
        assert!(
            incompatibleIndex(check_column_schema(& column_schema(1).unwrap(), dim)).len() ==
            1
        );
    }
    assert!(column_schema(i32::MAX as usize).is_ok());
}
