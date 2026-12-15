use crate::a::access_method::AccessMethod;
use crate::a::cell_id::CellId;
use crate::a::d_type::DTypeD;
use crate::a::entry_id::EntryId;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::node_id::NodeId;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::b::index_error::IndexError::NotFound;
use std::sync::atomic::Ordering::SeqCst;

impl Index for FakeIndexLoad {
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }

    fn cell_entries(&self, _cell: CellId) -> Result<Vec<EntryId>, IndexError> {
        Err(NotFound)
    }

    fn children(&self, _node: NodeId) -> Result<Vec<NodeId>, IndexError> {
        Err(NotFound)
    }

    fn delete(&self, _id: EntryId) -> Result<Option<Stamp>, IndexError> {
        Ok(None)
    }

    fn dtype(&self) -> DTypeD {
        DTypeD::F32
    }

    fn read(&self, id: EntryId) -> PayloadIndex {
        self.touches.fetch_add(1, SeqCst);
        self.meet();
        self.reads.lock().unwrap().push(id.0);
        PayloadIndex::default()
    }

    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.touches.fetch_add(1, SeqCst);
        self.entries.get(&id.0).map(|&s| Stamp(s))
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.touches.fetch_add(1, SeqCst);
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
