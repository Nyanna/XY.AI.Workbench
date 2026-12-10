use crate::a::access_method::AccessMethod;
use crate::a::d_type::DType;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::a::node_id::NodeId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bare::bare;
use std::result::Result::Err;

#[test]
fn index_contract_basics() {
    let (s, _) = bare();
    assert_eq!(s.dtype(), DType::F16);
    assert!(s.access_methods().is_empty());
    assert!(matches!(s.root(), Err(IndexError::Unsupported(AccessMethod::Subtree))));
}
