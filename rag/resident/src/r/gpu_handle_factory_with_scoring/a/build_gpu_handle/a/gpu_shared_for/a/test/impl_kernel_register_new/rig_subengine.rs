use crate::h::queue_registrations::QueueRegistrations;
use crate::i::subengine_core::SubengineCore;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_policy::TestPolicy;
use std::sync::Arc;

pub(crate) struct RigSubengine {
    pub(crate) core: SubengineCore,
    pub(crate) regs: Arc<QueueRegistrations>,
    pub(crate) factory: Arc<TestFactory>,
    pub(crate) policy: Arc<TestPolicy>,
}
