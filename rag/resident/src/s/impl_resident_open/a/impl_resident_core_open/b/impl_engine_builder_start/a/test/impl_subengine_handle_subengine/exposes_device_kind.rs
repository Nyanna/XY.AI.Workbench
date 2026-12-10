use crate::a::device_kind::DeviceKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_subengine_handle_subengine::tests::fixture_subengine_test::FixtureSubengineTest;
use crate::j::subengine_handle::SubengineHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_subengine_handle_subengine::tests::fixture_subengine::fixtureSubengine;

#[test]
fn exposes_device_kind() {
    assert_eq!(fixtureSubengine(DeviceKind::Gpu, 1).handle.device(), DeviceKind::Gpu);
    assert_eq!(fixtureSubengine(DeviceKind::Cpu, 1).handle.device(), DeviceKind::Cpu);
}
