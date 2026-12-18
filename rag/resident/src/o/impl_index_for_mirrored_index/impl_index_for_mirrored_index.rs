use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::a::cell_id::CellId;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::l::inner_state::InnerState;
use crate::m::mirrored_index::MirroredIndex;
use crate::a::node_id::NodeId;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::summary_index::SummaryIndex;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::index_id::IndexId;
use crate::a::save_outcome::SaveOutcome;
impl Index for MirroredIndex {
    fn access_methods(&self) -> &[AccessMethod] {
        self.base.access_methods()
    }
    fn byte_ranges(
        &self,
        first: EntryId,
        last: EntryId,
    ) -> Result<Vec<ByteRange>, IndexError> {
        self.base.byte_ranges(first, last)
    }
    fn cell_entries(&self, cell: CellId) -> Result<Vec<EntryId>, IndexError> {
        self.base.cell_entries(cell)
    }
    fn children(&self, node: NodeId) -> Result<Vec<NodeId>, IndexError> {
        self.base.children(node)
    }
    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        self.base.delete(id)
    }
    fn id(&self) -> IndexId {
        self.base.id()
    }
    fn save(&self) -> Result<SaveOutcome, IndexError> {
        self.base.save()
    }
    fn dtype(&self) -> DTypeD {
        self.base.dtype()
    }
    fn read(&self, id: EntryId) -> PayloadIndex {
        self.base.read(id)
    }
    fn root(&self) -> Result<NodeId, IndexError> {
        self.base.root()
    }
    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.base.stamp(id)
    }
    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.base.stamps()
    }
    fn subscribe(&self) -> StampObserver {
        self.base.subscribe()
    }
    fn summary(&self, node: NodeId) -> Result<SummaryIndex, IndexError> {
        self.base.summary(node)
    }
    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        let stamp = self.base.write(id, payload)?;
        self.inner.note_write(id, stamp);
        Ok(stamp)
    }
    fn write_many(
        &self,
        items: &[(EntryId, PayloadRef<'_>)],
    ) -> Result<Vec<(EntryId, Stamp)>, IndexError> {
        let written = self.base.write_many(items)?;
        for (id, stamp) in &written {
            self.inner.note_write(*id, *stamp);
        }
        Ok(written)
    }
}
