use crate::c::capability_set::CapabilitySet;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::cpu_subengine_config::CpuSubengineConfig;
use crate::a::device_kind::DeviceKind;
use crate::e::model_registry::ModelRegistry;
use crate::a::name::Name;
use crate::a::queue_kind::QueueKind;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::config_cpu::configCpu;
use crate::j::impl_subengine_core_new::a::cpu_reference::cpu_reference;
use crate::c::fp32::fp32;
use crate::c::int8::int8;
use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::registry_cpu::registryCpu;
use crate::c::scoring_fn::scoring;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::sub_with::sub_with;
use std::ops::Deref;
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn extra_and_shared_capabilities_are_merged_into_the_core() {
    let mut cfg = configCpu();
    cfg.extra_capabilities = CapabilitySet::new().with(crate::c::scoring_fn::scoring(), crate::c::int8::int8());
    let sub = sub_with(cfg, registryCpu());
    let caps = Subengine::capabilities(&*sub);
    assert!(caps[0].1.contains(& crate::c::scoring_fn::scoring(), & crate::c::int8::int8()));
    assert!(caps[0].1.contains(& crate::c::scoring_fn::scoring(), & crate::c::fp32::fp32()));
    assert!(caps[0].1.is_within(& cpu_reference()));
    assert_eq!(caps[1].1, caps[0].1);
    let mut cfg = configCpu();
    cfg.extra_capabilities = CapabilitySet::new().with(crate::c::scoring_fn::scoring(), crate::c::int8::int8());
    cfg.shared_capabilities = Some(precision_capabilities(DeviceKind::Cpu));
    let sub = sub_with(cfg, registryCpu());
    let caps = Subengine::capabilities(&*sub);
    assert_eq!(caps[1].1, precision_capabilities(DeviceKind::Cpu));
}
