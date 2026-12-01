use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_preprocessing_id::KEY_PREPROCESSING_ID;
use crate::a::mismatch::Mismatch;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::header_index::headerIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::keys::keys;
use std::clone::Clone;
use std::ops::Index;
use std::string::String;

#[test]
fn binding_detects_single_deviation() {
    let expected = headerIndex();
    let mut file = expected.clone();
    file.preprocessing_id = String::new();
    let m = incompatibleIndex(file.check_binding(&expected));
    assert_eq!(keys(& m), [KEY_PREPROCESSING_ID]);
    assert_eq!(m[0].expected, "prep");
    assert_eq!(m[0].found, "");
}
