use crate::a::device_kind::DeviceKind;
use crate::f::finished_lane::FinishedLane;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine_test::FixtureSubengineTest;
use crate::j::subengine_handle::SubengineHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine::fixtureSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::lane_with_tag::lane_with_tag;
use std::ops::Deref;
use crate::a::device_kind::DeviceKind::GpuKind;

#[test]
fn owned_lane_is_handled() {
    let fx = fixtureSubengine(GpuKind, 7);
    assert!(fx.handle.on_finished(lane_with_tag(7)).is_ok());
    assert_eq!(* fx.handled.lock().unwrap(), vec![7]);
}
