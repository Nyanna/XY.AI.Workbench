use crate::b::index_header::IndexHeader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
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
