use crate::h::queue_registrations::QueueRegistrations;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::d::subengine_config::SubengineConfig;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_with::rig_with;
use std::sync::Arc;

pub(crate) fn rigSubengine(cfg: SubengineConfig) -> RigSubengine {
    rig_with(cfg, Arc::new(QueueRegistrations::new()))
}
