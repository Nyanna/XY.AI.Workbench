use crate::b::compute_path::ComputePath;
use crate::g::kernel_register::KernelRegister;
use crate::h::queue_registrations::QueueRegistrations;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_policy::TestPolicy;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_register::cpu_register;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::scorer_path::scorer_path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) fn config_error(cfg: SubengineConfig) -> SubengineError {
    let result = SubengineCore::new(
        cfg,
        TestFactory::new(false),
        Arc::new(TestPolicy {
            calls: AtomicUsize::new(0),
            answer: scorer_path(),
        }),
        cpu_register(),
        Arc::new(QueueRegistrations::new()),
    );
    match result {
        Err(e) => e,
        Ok(_) => panic!("configuration was accepted"),
    }
}
