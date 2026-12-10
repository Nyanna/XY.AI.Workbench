use crate::b::compute_path::ComputePath;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::cpu_subengine_config::CpuSubengineConfig;
use crate::d::kernel::Kernel;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::config_cpu::configCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::registry_cpu::registryCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::score_path::score_path;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::sub_with::sub_with;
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
