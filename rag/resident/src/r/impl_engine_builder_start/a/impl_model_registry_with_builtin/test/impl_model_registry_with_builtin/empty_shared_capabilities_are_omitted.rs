use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_subengine::configSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::own_caps::own_caps;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine_fn::rigSubengine;
use std::cmp::PartialEq;

#[test]
fn empty_shared_capabilities_are_omitted() {
    let mut cfg = configSubengine("cpu0", DeviceHandle::Cpu);
    cfg.shared_capabilities = CapabilitySet::new();
    let r = rigSubengine(cfg);
    assert!(r.core.capabilities() == vec![(QueueKind::Cpu, own_caps())]);
    r.core.adopt_scorer();
    r.core.activate().unwrap();
    assert_eq!(r.regs.entries(QueueKind::Cpu).len(), 1);
    assert!(r.regs.entries(QueueKind::Shared).is_empty());
}
