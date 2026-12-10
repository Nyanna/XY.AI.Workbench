use crate::b::compute_path::ComputePath;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::g::kernel_register::KernelRegister;
use crate::h::queue_registrations::QueueRegistrations;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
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
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_register::gpu_register;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::scorer_path::scorer_path;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) fn rig_with(cfg: SubengineConfig, regs: Arc<QueueRegistrations>) -> RigSubengine {
    let gpu = cfg.device.kind() == DeviceKind::Gpu;
    let factory = TestFactory::new(gpu);
    let policy = Arc::new(TestPolicy {
        calls: AtomicUsize::new(0),
        answer: scorer_path(),
    });
    let kernels = if gpu { gpu_register() } else { cpu_register() };
    let core = SubengineCore::new(
            cfg,
            factory.clone(),
            policy.clone(),
            kernels,
            regs.clone(),
        )
        .unwrap_or_else(|e| panic!("valid configuration rejected: {e}"));
    RigSubengine { core, regs, factory, policy }
}
