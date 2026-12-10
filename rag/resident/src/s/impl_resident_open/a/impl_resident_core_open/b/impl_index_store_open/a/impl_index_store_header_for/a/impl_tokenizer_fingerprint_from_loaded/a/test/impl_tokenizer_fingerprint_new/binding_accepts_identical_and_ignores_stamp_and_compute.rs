use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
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
