use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::own_caps::own_caps;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine_fn::rigSubengine;
use std::cmp::PartialEq;
use crate::a::device_handle::DeviceHandle::CpuHandle;

#[test]
fn empty_shared_capabilities_are_omitted() {
    let mut cfg = configSubengine("cpu0", CpuHandle);
    cfg.shared_capabilities = CapabilitySet::new();
    let r = rigSubengine(cfg);
    assert!(r.core.capabilities() == vec![(QueueKind::Cpu, own_caps())]);
    r.core.adopt_scorer();
    r.core.activate().unwrap();
    assert_eq!(r.regs.entries(QueueKind::Cpu).len(), 1);
    assert!(r.regs.entries(QueueKind::Shared).is_empty());
}
