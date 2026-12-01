use crate::l::impl_cpu_subengine_new::a::cpu_deps::CpuDeps;
use crate::e::model_registry::ModelRegistry;
use crate::h::queue_registrations::QueueRegistrations;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn deps(models: Arc<ModelRegistry>) -> (CpuDeps, Arc<QueueRegistrations>) {
    let registrations = Arc::new(QueueRegistrations::new());
    let deps = CpuDeps {
        models,
        registrations: Arc::clone(&registrations),
    };
    (deps, registrations)
}
