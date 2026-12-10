use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_deps::CpuDeps;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::cpu_subengine_config::CpuSubengineConfig;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::model_setup::ModelSetup;
use crate::h::queue_registrations::QueueRegistrations;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_setup::e5_setup;
use std::sync::Arc;

/// CPU sub-engine with the e5 model registered; nothing is loaded yet.
pub(crate) fn e5_subengine() -> Arc<CpuSubengine> {
    let deps = CpuDeps {
        models: Arc::new(ModelRegistry::with_builtin()),
        registrations: Arc::new(QueueRegistrations::new()),
    };
    let sub = CpuSubengine::new(CpuSubengineConfig::new("cpu"), deps).unwrap();
    sub.register_model(e5_model(), e5_setup()).unwrap();
    sub
}
