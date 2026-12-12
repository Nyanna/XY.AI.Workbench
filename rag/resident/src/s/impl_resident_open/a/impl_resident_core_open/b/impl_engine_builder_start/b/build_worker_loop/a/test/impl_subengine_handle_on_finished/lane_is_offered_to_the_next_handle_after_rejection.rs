use crate::a::device_kind::DeviceKind;
use crate::f::finished_lane::FinishedLane;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine_test::FixtureSubengineTest;
use crate::j::subengine_handle::SubengineHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine::fixtureSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::lane_with_tag::lane_with_tag;
use std::ops::Deref;

#[test]
fn lane_is_offered_to_the_next_handle_after_rejection() {
    let first = fixtureSubengine(DeviceKind::Gpu, 1);
    let second = fixtureSubengine(DeviceKind::Gpu, 2);
    let lane = first.handle.on_finished(lane_with_tag(2)).err().unwrap();
    assert!(second.handle.on_finished(lane).is_ok());
    assert_eq!(* second.handled.lock().unwrap(), vec![2]);
}
