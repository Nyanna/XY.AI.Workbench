use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::a::cell_id::CellId;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::b::index_error::IndexError;
use crate::a::node_id::NodeId;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::summary_index::SummaryIndex;
use crate::a::access_method::AccessMethod::Centroid;
use crate::a::access_method::AccessMethod::Prefix;
use crate::a::access_method::AccessMethod::Range;
use crate::a::access_method::AccessMethod::Subtree;
use crate::b::index_error::IndexError::Unsupported;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::save_outcome::SaveOutcome;
use crate::b::index_error::IndexError::Backend;
use crate::a::index_id::IndexId;
use std::any::type_name;
pub(crate) trait Index: Send + Sync {
    /// In-memory implementations may use their type name; named stores override it.
    fn id(&self) -> IndexId {
        IndexId(type_name::<Self>().to_owned())
    }
    fn dtype(&self) -> DTypeD;
    fn access_methods(&self) -> &[AccessMethod];
    fn stamp(&self, id: EntryId) -> Option<Stamp>;
    /// Snapshot of all (id, stamp), ascending by id.
    fn stamps(&self) -> Vec<(EntryId, Stamp)>;
    /// Reads the entry; may block. Missing entry yields `Payload::default()`.
    fn read(&self, id: EntryId) -> PayloadIndex;
    /// Replaces the entry entirely. Returns the stamp of exactly this write.
    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError>;
    /// Writes in order, stopping at the first error. Not atomic.
    fn write_many(
        &self,
        items: &[(EntryId, PayloadRef<'_>)],
    ) -> Result<Vec<(EntryId, Stamp)>, IndexError> {
        let mut out = Vec::with_capacity(items.len());
        for (id, payload) in items {
            let stamp = self.write(*id, *payload)?;
            out.push((*id, stamp));
        }
        Ok(out)
    }
    /// Deletes the entry. `Some(stamp)` of the delete, `None` if absent.
    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError>;
    /// Level signal; a new observer starts at the current max stamp.
    fn subscribe(&self) -> StampObserver;
    /// Persists this index to its existing destinations; composites delegate to their children.
    fn save(&self) -> Result<SaveOutcome, IndexError> {
        Err(Backend("this index does not support persistence".into()))
    }
    fn set_lazy_persistence(&self, _enabled: bool) -> bool {
        false
    }
    fn summary(&self, node: NodeId) -> Result<SummaryIndex, IndexError> {
        let _ = node;
        Err(Unsupported(Centroid))
    }
    fn children(&self, node: NodeId) -> Result<Vec<NodeId>, IndexError> {
        let _ = node;
        Err(Unsupported(Subtree))
    }
    fn root(&self) -> Result<NodeId, IndexError> {
        Err(Unsupported(Subtree))
    }
    fn cell_entries(&self, cell: CellId) -> Result<Vec<EntryId>, IndexError> {
        let _ = cell;
        Err(Unsupported(Prefix))
    }
    fn byte_ranges(
        &self,
        first: EntryId,
        last: EntryId,
    ) -> Result<Vec<ByteRange>, IndexError> {
        let _ = (first, last);
        Err(Unsupported(Range))
    }
}
