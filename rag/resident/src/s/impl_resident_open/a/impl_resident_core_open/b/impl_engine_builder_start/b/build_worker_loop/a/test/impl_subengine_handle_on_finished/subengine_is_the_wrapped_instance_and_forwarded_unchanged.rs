use crate::a::device_kind::DeviceKind;
use crate::i::feed_factory::FeedFactory;
use crate::f::finished_lane::FinishedLane;
use crate::g::finished_router::FinishedRouter;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::stub_subengine::StubSubengine;
use crate::f::subengine::Subengine;
use crate::j::subengine_handle::SubengineHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::stub::stub;
use std::clone::Clone;
use std::result::Result::Err;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::a::device_kind::DeviceKind::CpuKind;

#[test]
fn subengine_is_the_wrapped_instance_and_forwarded_unchanged() {
    let inner = stub("wrapped");
    let dynamic: Arc<dyn Subengine> = inner.clone();
    let feeds: FeedFactory = Arc::new(Vec::new);
    let router: FinishedRouter = Arc::new(Err);
    let handle = SubengineHandle::new(dynamic.clone(), CpuKind, feeds, router);
    assert!(Arc::ptr_eq(handle.subengine(), & dynamic));
    assert_eq!(handle.subengine().name(), "wrapped");
    handle.subengine().start().unwrap();
    assert_eq!(inner.starts.load(Ordering::SeqCst), 1);
}
