use crate::a::device_handle::DeviceHandle;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_subengine::configSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine_fn::rigSubengine;

#[test]
fn offers_are_unchanged_and_without_duplicates() {
    let mut cfg = configSubengine("cpu0", DeviceHandle::Cpu);
    cfg.offers = vec![ResourceKind::Scorer, ResourceKind::Encoder, ResourceKind::Scorer];
    let r = rigSubengine(cfg);
    assert_eq!(r.core.offers(), vec![ResourceKind::Scorer, ResourceKind::Encoder]);
    r.core.activate().unwrap();
    assert_eq!(r.core.offers(), vec![ResourceKind::Scorer, ResourceKind::Encoder]);
}
