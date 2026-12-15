use crate::a::access_method::AccessMethod;
use crate::a::d_type::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::e::load_manager::LoadManager;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::node_id::NodeId;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use crate::b::summary_index::SummaryIndex;
use std::convert::From;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Weak;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::a::access_method::AccessMethod::Centroid;
use crate::a::access_method::AccessMethod::Range;
use crate::b::index_error::IndexError::NotFound;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::FailOn;
use std::sync::atomic::Ordering::SeqCst;

impl Index for MockIndexLoad {
    fn access_methods(&self) -> &[AccessMethod] {
        &[Centroid]
    }

    fn delete(&self, _id: EntryId) -> Result<Option<Stamp>, IndexError> {
        Ok(None)
    }

    fn dtype(&self) -> DTypeD {
        DTypeD::F32
    }

    fn read(&self, _id: EntryId) -> PayloadIndex {
        PayloadIndex::default()
    }

    fn stamp(&self, _id: EntryId) -> Option<Stamp> {
        None
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        Vec::new()
    }

    fn subscribe(&self) -> StampObserver {
        StampSignal::new(Stamp(0)).observer()
    }

    fn summary(&self, node: NodeId) -> Result<SummaryIndex, IndexError> {
        self.calls.fetch_add(1, SeqCst);
        if let Some(m) = self.manager.get().and_then(Weak::upgrade) {
            let _ = m.resident_bytes();
        }
        match self.mode {
            Mode::Unsupported => Err(IndexError::Unsupported(Centroid)),
            FailOn(n) if n == node.0 => Err(NotFound),
            _ => {
                Ok(SummaryIndex {
                    node,
                    centroid: SharedBytes::from(vec![0u8; node.0 as usize]),
                    count: 1,
                    stamp: Stamp(1),
                })
            }
        }
    }

    fn write(
        &self,
        _id: EntryId,
        _payload: PayloadRef<'_>,
    ) -> Result<Stamp, IndexError> {
        Err(IndexError::Unsupported(Range))
    }
}
