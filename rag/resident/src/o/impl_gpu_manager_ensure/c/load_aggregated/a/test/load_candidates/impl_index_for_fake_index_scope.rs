use crate::a::access_method::AccessMethod;
use crate::a::cell_id::CellId;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::node_id::NodeId;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use crate::b::index_error::IndexError::NotFound;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Index for FakeIndexScope {
    fn access_methods(&self) -> &[AccessMethod] {
        &self.methods
    }

    fn cell_entries(&self, cell: CellId) -> Result<Vec<EntryId>, IndexError> {
        self.touch();
        self.cells
            .get(&cell.0)
            .map(|c| c.iter().map(|&n| EntryId(n)).collect())
            .ok_or(NotFound)
    }

    fn children(&self, node: NodeId) -> Result<Vec<NodeId>, IndexError> {
        self.touch();
        self.tree
            .get(&node.0)
            .map(|c| c.iter().map(|&n| NodeId(n)).collect())
            .ok_or(NotFound)
    }

    fn delete(&self, _id: EntryId) -> Result<Option<Stamp>, IndexError> {
        Ok(None)
    }

    fn dtype(&self) -> DTypeD {
        DTypeD::F32
    }

    fn read(&self, id: EntryId) -> PayloadIndex {
        self.touch();
        self.reads.lock().unwrap().push(id.0);
        PayloadIndex::default()
    }

    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.touch();
        self.entries.get(&id.0).map(|&s| Stamp(s))
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.touch();
        self.entries.iter().map(|(&i, &s)| (EntryId(i), Stamp(s))).collect()
    }

    fn subscribe(&self) -> StampObserver {
        self.signal.observer()
    }

    fn write(
        &self,
        _id: EntryId,
        _payload: PayloadRef<'_>,
    ) -> Result<Stamp, IndexError> {
        Ok(Stamp(0))
    }
}
