use crate::a::device_kind::DeviceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine_test::FixtureSubengineTest;
use crate::j::subengine_handle::SubengineHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine::fixtureSubengine;
use std::sync::atomic::Ordering;
use crate::a::device_kind::DeviceKind::GpuKind;

#[test]
fn feeds_for_worker_builds_a_fresh_set_per_call() {
    let fx = fixtureSubengine(GpuKind, 1);
    assert_eq!(fx.builds.load(Ordering::SeqCst), 0);
    let first = fx.handle.feeds_for_worker();
    let second = fx.handle.feeds_for_worker();
    assert_eq!(first.len(), 1);
    assert_eq!(second.len(), 1);
    assert_eq!(fx.builds.load(Ordering::SeqCst), 2);
}
