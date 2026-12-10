use crate::c::capability_set::CapabilitySet;
use crate::a::queue_kind::QueueKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::own_caps::own_caps;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::shared_caps::shared_caps;
use std::cmp::PartialEq;
use std::ops::Index;

#[test]
fn capabilities_list_own_and_shared() {
    let r = cpu_rig();
    let caps = r.core.capabilities();
    assert!(
        caps == vec![(QueueKind::Cpu, own_caps()), (QueueKind::Shared, shared_caps())]
    );
    assert!(caps == r.core.capabilities());
    let g = gpu_rig();
    assert!(g.core.capabilities() [0].0 == QueueKind::Gpu);
}
