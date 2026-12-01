use crate::e::cell_selector::CellSelector;
use crate::g::kernel_register::KernelRegister;
use crate::e::model_registry::ModelRegistry;
use crate::h::queue_registrations::QueueRegistrations;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

/// Shared by all sub-engines of the process.
#[derive(Clone)]
pub(crate) struct GpuShared {
    pub(crate) kernels: Arc<KernelRegister>,
    pub(crate) registry: Arc<ModelRegistry>,
    pub(crate) registrations: Arc<QueueRegistrations>,
    pub(crate) resolver: Arc<ScopeResolverRegistry>,
    pub(crate) cell_selector: Option<Arc<dyn CellSelector>>,
}
