use crate::b::index_header::IndexHeader;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::header_index::headerIndex;
use std::clone::Clone;

#[test]
fn derived_values() {
    let h = headerIndex();
    assert_eq!(h.dimension(), h.dimension);
    let stamped = h.with_max_stamp(77);
    assert_eq!(stamped.max_stamp, 77);
    assert_eq!(stamped.with_max_stamp(0), h);
    let mut small = h.clone();
    small.dimension = 3;
    assert_eq!(small.vector_bytes(), 6);
    small.dimension = usize::MAX;
    assert_eq!(small.vector_bytes(), usize::MAX);
}
