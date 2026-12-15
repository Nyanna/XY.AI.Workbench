use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_deps::CpuDeps;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::cpu_subengine_config::CpuSubengineConfig;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::config_cpu::configCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::deps::deps;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::registry_cpu::registryCpu;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::Index;
use std::option::Option::None;
use std::vec::Vec;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::lane_kind::LaneKind::CopyH2D;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn trait_methods_delegate_and_activation_only_creates_lanes() {
    let (deps, registrations) = deps(registryCpu());
    let sub = CpuSubengine::new(configCpu(), deps).unwrap();
    Subengine::start(&*sub).unwrap();
    Subengine::start(&*sub).unwrap();
    assert!(! sub.core().is_active());
    sub.announce(
        &ResourceRequirements::new(
            Scorer,
            Any,
        ),
    );
    assert_eq!(sub.core().pending_announcements().len(), 1);
    Subengine::activate(&*sub).unwrap();
    Subengine::activate(&*sub).unwrap();
    assert!(sub.core().is_active());
    assert!(sub.core().pending_announcements().is_empty());
    assert_eq!(registrations.entries_of(QueueKind::Cpu, ResourceKind::Scorer).len(), 1);
    assert_eq!(
        registrations.entries_of(QueueKind::Shared, ResourceKind::Scorer).len(), 1
    );
    let lanes = &registrations.entries_of(Cpu, Scorer)[0].lanes;
    let kinds: Vec<LaneKind> = lanes.iter().map(|(k, _)| *k).collect();
    assert_eq!(
        kinds, vec![LaneKind::Query, LaneKind::Insert, LaneKind::Update,
        LaneKind::CopyH2D]
    );
    let ran = sub
        .core()
        .with_lane(CopyH2D, |lane| lane.stream().is_none())
        .unwrap();
    assert!(ran);
    assert!(! sub.is_loaded(ResourceKind::Encoder, None));
}
