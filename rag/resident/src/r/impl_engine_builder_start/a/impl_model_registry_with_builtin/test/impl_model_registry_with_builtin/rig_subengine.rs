use crate::h::queue_registrations::QueueRegistrations;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::test_factory::TestFactory;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::test_policy::TestPolicy;
use std::sync::Arc;

pub(crate) struct RigSubengine {
    pub(crate) core: SubengineCore,
    pub(crate) regs: Arc<QueueRegistrations>,
    pub(crate) factory: Arc<TestFactory>,
    pub(crate) policy: Arc<TestPolicy>,
}
