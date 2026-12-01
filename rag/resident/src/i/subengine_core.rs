use crate::e::kernel_provider::KernelProvider;
use crate::f::lane_factory::LaneFactory;
use crate::f::path_policy::PathPolicy;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::state_subengine::StateSubengine;
use crate::d::subengine_config::SubengineConfig;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct SubengineCore {
    pub(crate) cfg: SubengineConfig,
    pub(crate) lane_factory: Arc<dyn LaneFactory>,
    pub(crate) policy: Arc<dyn PathPolicy>,
    pub(crate) kernels: Arc<dyn KernelProvider>,
    pub(crate) registrations: Arc<QueueRegistrations>,
    /// Serializes `activate`; never held together with a state lock across a factory call.
    pub(crate) activation: Mutex<()>,
    pub(crate) state: Mutex<StateSubengine>,
}

#[cfg(test)]
#[path = "test/subengine_core.rs"]
mod tests;
