use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;

#[test]
fn adoption_after_activation_registers_at_once_without_duplicates() {
    let r = cpu_rig();
    r.core.activate().unwrap();
    r.core.adopt_scorer();
    assert_eq!(r.regs.entries(QueueKind::Cpu).len(), 1);
    r.core.adopt_scorer();
    r.core.activate().unwrap();
    assert_eq!(r.regs.entries(QueueKind::Cpu).len(), 1);
    assert_eq!(r.regs.entries(QueueKind::Shared).len(), 1);
}
