use crate::a::device_handle::DeviceHandle;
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
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use std::sync::atomic::Ordering;

#[test]
fn new_and_start_create_nothing() {
    let r = cpu_rig();
    assert!(! r.core.is_active());
    assert_eq!(r.core.device(), DeviceHandle::Cpu);
    assert_eq!(r.core.name(), "cpu0");
    assert!(r.core.start().is_ok());
    assert!(r.core.start().is_ok());
    assert_eq!(r.factory.calls.load(Ordering::SeqCst), 0);
    assert!(! r.core.is_active());
    assert!(r.regs.entries(QueueKind::Cpu).is_empty());
}
