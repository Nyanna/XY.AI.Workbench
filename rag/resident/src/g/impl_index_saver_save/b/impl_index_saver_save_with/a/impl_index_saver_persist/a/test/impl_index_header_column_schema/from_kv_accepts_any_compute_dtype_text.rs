use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_compute_dtype::KEY_COMPUTE_DTYPE;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::header_index::headerIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::with_kv::with_kv;

#[test]
fn from_kv_accepts_any_compute_dtype_text() {
    let h = headerIndex();
    let parsed = IndexHeader::from_kv(&with_kv(&h, KEY_COMPUTE_DTYPE, "")).unwrap();
    assert_eq!(parsed.compute_dtype, "");
}
