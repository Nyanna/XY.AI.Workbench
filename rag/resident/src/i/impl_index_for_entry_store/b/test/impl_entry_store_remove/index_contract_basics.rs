use crate::a::access_method::AccessMethod;
use crate::a::d_type::DType;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use crate::a::node_id::NodeId;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::bare::bare;
use std::result::Result::Err;

#[test]
fn index_contract_basics() {
    let (s, _) = bare();
    assert_eq!(s.dtype(), DType::F16);
    assert!(s.access_methods().is_empty());
    assert!(matches!(s.root(), Err(IndexError::Unsupported(AccessMethod::Subtree))));
}
