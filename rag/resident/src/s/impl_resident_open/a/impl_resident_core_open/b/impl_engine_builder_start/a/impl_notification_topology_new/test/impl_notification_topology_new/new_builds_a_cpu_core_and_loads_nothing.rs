use crate::c::capability_set::CapabilitySet;
use crate::i::cpu_deps::CpuDeps;
use crate::c::cpu_error::CpuError;
use crate::k::impl_cpu_subengine_worker_load::a::cpu_load::CpuLoad;
use crate::j::cpu_subengine::CpuSubengine;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::cpu_subengine_config::CpuSubengineConfig;
use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::a::name::Name;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::config_cpu::configCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::deps::deps;
use crate::c::fp32_fn::fp32;
use crate::a::logical_cores::logical_cores;
use crate::c::operands::operands;
use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::registry_cpu::registryCpu;
use crate::c::scoring_fn::scoring;
use crate::c::fp32_fn::fp32 as fp32_capability;
use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Normalizer;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use std::clone::Clone;
use std::ops::Deref;
use std::option::Option::None;

#[test]
fn new_builds_a_cpu_core_and_loads_nothing() {
    let (deps, _) = deps(registryCpu());
    let sub = CpuSubengine::new(configCpu(), deps).unwrap();
    let expected = precision_capabilities(Cpu);
    let mut fp32 = CapabilitySet::new();
    fp32.add(operands(), fp32_capability());
    fp32.add(scoring(), fp32_capability());
    assert_eq!(expected, fp32);
    assert_eq!(
        Subengine::capabilities(&* sub), vec![(QueueKind::Cpu, expected.clone()),
        (QueueKind::Shared, expected)]
    );
    assert_eq!(Subengine::name(&* sub), "cpu0");
    assert_eq!(Subengine::offers(&* sub), configCpu().offers);
    assert_eq!(sub.default_dtype(), DTypeD::F32);
    assert_eq!(
        sub.worker_load(), CpuLoad { active_workers : 0, cores : logical_cores() }
    );
    assert_eq!(sub.core().device(), DeviceHandle::Cpu);
    assert!(! sub.core().is_active());
    for kind in [
        Tokenizer,
        Normalizer,
        Encoder,
        Scorer,
        Index,
    ] {
        assert!(! sub.is_loaded(kind, None));
    }
}
