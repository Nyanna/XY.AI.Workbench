use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::a::cell_id::CellId;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::node_id::NodeId;
use crate::d::reference_index::ReferenceIndex;
use crate::b::summary_index::SummaryIndex;
#[cfg(test)]
use crate::f::impl_reference_index_len::tests::index_fn::index;
use std::result::Result;
use std::vec::Vec;

#[test]
fn optional_methods_unsupported() {
    let ix = index();
    assert!(ix.access_methods().is_empty());
    assert_eq!(ix.summary(NodeId(0)).unwrap_err(), IndexError::Unsupported(AccessMethod::Centroid));
    assert_eq!(ix.children(NodeId(0)).unwrap_err(), IndexError::Unsupported(AccessMethod::Subtree));
    assert_eq!(ix.root().unwrap_err(), IndexError::Unsupported(AccessMethod::Subtree));
    assert_eq!(ix.cell_entries(CellId(0)).unwrap_err(), IndexError::Unsupported(AccessMethod::Prefix));
    let r: Result<Vec<ByteRange>, _> = ix.byte_ranges(EntryId(0), EntryId(1));
    assert_eq!(r.unwrap_err(), IndexError::Unsupported(AccessMethod::Range));
}
