use crate::a::device_kind::DeviceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine_test::FixtureSubengineTest;
use crate::j::subengine_handle::SubengineHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine::fixtureSubengine;

#[test]
fn exposes_device_kind() {
    assert_eq!(fixtureSubengine(DeviceKind::GpuKind, 1).handle.device(), DeviceKind::GpuKind);
    assert_eq!(fixtureSubengine(DeviceKind::CpuKind, 1).handle.device(), DeviceKind::CpuKind);
}
