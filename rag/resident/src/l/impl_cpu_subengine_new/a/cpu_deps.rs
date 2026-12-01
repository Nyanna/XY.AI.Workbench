use crate::e::model_registry::ModelRegistry;
use crate::h::queue_registrations::QueueRegistrations;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct CpuDeps {
    pub(crate) models: Arc<ModelRegistry>,
    pub(crate) registrations: Arc<QueueRegistrations>,
}
