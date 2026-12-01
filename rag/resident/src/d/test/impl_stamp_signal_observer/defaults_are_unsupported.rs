use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::a::cell_id::CellId;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::d::impl_stamp_signal_observer::tests::mem_index_index::MemIndexIndex;
use crate::a::node_id::NodeId;
use crate::b::summary_index::SummaryIndex;

#[test]
fn defaults_are_unsupported() {
    let idx = MemIndexIndex::new();
    assert_eq!(
        idx.summary(NodeId(1)).unwrap_err(),
        IndexError::Unsupported(AccessMethod::Centroid)
    );
    assert_eq!(idx.root().unwrap_err(), IndexError::Unsupported(AccessMethod::Subtree));
    assert_eq!(
        idx.children(NodeId(1)).unwrap_err(),
        IndexError::Unsupported(AccessMethod::Subtree)
    );
    assert_eq!(
        idx.cell_entries(CellId(1)).unwrap_err(),
        IndexError::Unsupported(AccessMethod::Prefix)
    );
    assert_eq!(
        idx.byte_ranges(EntryId(0), EntryId(1)).unwrap_err(),
        IndexError::Unsupported(AccessMethod::Range)
    );
}
