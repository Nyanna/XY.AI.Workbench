use crate::h::queue_registrations::QueueRegistrations;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_policy::TestPolicy;
use std::sync::Arc;

pub(crate) struct RigSubengine {
    pub(crate) core: SubengineCore,
    pub(crate) regs: Arc<QueueRegistrations>,
    pub(crate) factory: Arc<TestFactory>,
    pub(crate) policy: Arc<TestPolicy>,
}
