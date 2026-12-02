use crate::a::cpu_topology::CpuTopology;
use crate::d::cpu_subengine_config::CpuSubengineConfig;
use crate::e::model_registry::ModelRegistry;
use crate::h::queue_registrations::QueueRegistrations;
use crate::j::cpu_subengine::CpuSubengine;
use crate::l::impl_cpu_subengine_new::a::cpu_deps::CpuDeps;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::e5_setup::e5_setup;
use std::sync::Arc;

/// CPU sub-engine with the e5 model registered; nothing is loaded yet.
pub(crate) fn e5_subengine() -> Arc<CpuSubengine> {
    let deps = CpuDeps {
        models: Arc::new(ModelRegistry::with_builtin()),
        registrations: Arc::new(QueueRegistrations::new()),
    };
    let topology = CpuTopology::single_socket(1, 1).unwrap();
    let sub = CpuSubengine::new(CpuSubengineConfig::new("cpu", topology), deps).unwrap();
    sub.register_model(e5_model(), e5_setup()).unwrap();
    sub
}
