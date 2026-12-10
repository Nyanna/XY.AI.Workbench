use crate::a::device_kind::DeviceKind;
use crate::i::feed_factory::FeedFactory;
use crate::f::finished_lane::FinishedLane;
use crate::g::finished_router::FinishedRouter;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_subengine_handle_subengine::tests::stub_subengine::StubSubengine;
use crate::j::subengine_handle::SubengineHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_subengine_handle_subengine::tests::stub::stub;
use std::result::Result::Err;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn empty_feed_set_is_allowed() {
    let feeds: FeedFactory = Arc::new(Vec::new);
    let router: FinishedRouter = Arc::new(Err);
    let handle = SubengineHandle::new(stub("s"), DeviceKind::Cpu, feeds, router);
    assert!(handle.feeds_for_worker().is_empty());
}
