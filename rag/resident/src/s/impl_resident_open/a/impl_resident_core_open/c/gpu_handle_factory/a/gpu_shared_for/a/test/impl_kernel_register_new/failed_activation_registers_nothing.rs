use crate::a::lane_kind::LaneKind;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::option::Option::Some;

#[test]
fn failed_activation_registers_nothing() {
    let r = gpu_rig();
    r.core.adopt_scorer();
    *lock(&r.factory.fail) = Some(LaneKind::Query);
    assert!(r.core.activate().is_err());
    assert!(r.regs.entries(QueueKind::Gpu).is_empty());
    assert!(r.regs.entries(QueueKind::Shared).is_empty());
}
