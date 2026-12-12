use crate::a::device_kind::DeviceKind;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine_test::FixtureSubengineTest;
use crate::j::subengine_handle::SubengineHandle;
use crate::a::taken_via::TakenVia;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine::fixtureSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::lane_with_tag::lane_with_tag;

#[test]
fn foreign_lane_is_returned_unchanged() {
    let fx = fixtureSubengine(DeviceKind::Gpu, 7);
    let back = fx.handle.on_finished(lane_with_tag(9)).err().unwrap();
    assert_eq!(back.tag, 9);
    assert_eq!(back.via, TakenVia::Callback);
    assert!(back.result.is_ok());
    assert!(fx.handled.lock().unwrap().is_empty());
}
