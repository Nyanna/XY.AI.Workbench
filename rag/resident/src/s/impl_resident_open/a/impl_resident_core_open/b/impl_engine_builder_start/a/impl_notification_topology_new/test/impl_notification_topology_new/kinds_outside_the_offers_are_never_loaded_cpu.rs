use crate::b::compute_path::ComputePath;
use crate::j::cpu_subengine::CpuSubengine;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::cpu_subengine_config::CpuSubengineConfig;
use crate::d::kernel_enum::Kernel;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::config_cpu::configCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::registry_cpu::registryCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::score_path::score_path;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub_with::sub_with;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn kinds_outside_the_offers_are_never_loadedCpu() {
    let mut cfg = configCpu();
    cfg.offers = vec![ResourceKind::Scorer];
    let sub = sub_with(cfg, registryCpu());
    let _kernel = sub.core().kernel(&score_path()).unwrap();
    assert!(sub.is_loaded(ResourceKind::Scorer, None));
    assert!(! sub.is_loaded(ResourceKind::Index, None));
    assert!(! sub.is_loaded(ResourceKind::Tokenizer, None));
    assert!(! sub.is_loaded(ResourceKind::Encoder, Some(& ModelId::new("m"))));
}
