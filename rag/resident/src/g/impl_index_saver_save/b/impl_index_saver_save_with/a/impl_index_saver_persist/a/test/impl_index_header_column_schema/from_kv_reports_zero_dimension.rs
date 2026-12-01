use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::a::mismatch::Mismatch;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::header_index::headerIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::keys::keys;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::with_kv::with_kv;
use std::ops::Index;

#[test]
fn from_kv_reports_zero_dimension() {
    let m = incompatibleIndex(IndexHeader::from_kv(&with_kv(&headerIndex(), KEY_DIMENSION, "0")));
    assert_eq!(keys(& m), [KEY_DIMENSION]);
    assert_eq!(m[0].found, "0");
}
