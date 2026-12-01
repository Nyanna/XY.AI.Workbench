use crate::c::capability_set::CapabilitySet;
use crate::a::queue_kind::QueueKind;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::cpu_rig::cpu_rig;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::gpu_rig_fn::gpu_rig;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::own_caps::own_caps;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::shared_caps::shared_caps;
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
