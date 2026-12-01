use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::header_index::headerIndex;
use std::string::ToString;

#[test]
fn binding_accepts_identical_and_ignores_stamp_and_compute() {
    let h = headerIndex();
    h.check_binding(&h).unwrap();
    let mut other = h.with_max_stamp(999);
    other.compute_dtype = "cpu=F16,gpu=F32".to_string();
    other.check_binding(&h).unwrap();
    h.check_binding(&other).unwrap();
}
