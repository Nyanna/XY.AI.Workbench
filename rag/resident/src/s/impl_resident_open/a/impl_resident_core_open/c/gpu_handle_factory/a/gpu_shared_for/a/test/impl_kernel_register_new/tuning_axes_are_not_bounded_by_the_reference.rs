use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::device_handle::DeviceHandle;
use crate::g::kernel_register::KernelRegister;
use crate::a::name::Name;
use crate::h::queue_registrations::QueueRegistrations;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_policy::TestPolicy;
use crate::c::batch_size_capability::batch_sizeCapability;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_error_fn::config_error;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_register::cpu_register;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::invalid_text::invalid_text;
use crate::c::operands::operands;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::own_caps::own_caps;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::scorer_path::scorer_path;
use crate::c::thread_count::thread_count;
use crate::c::tile_size::tile_size;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

#[test]
fn tuning_axes_are_not_bounded_by_the_reference() {
    for device in [DeviceHandle::Cpu, DeviceHandle::Gpu(0)] {
        let mut cfg = configSubengine("x", device);
        cfg.own_capabilities = own_caps()
            .with(crate::c::batch_size_capability::batch_sizeCapability(), "1")
            .with(crate::c::batch_size_capability::batch_sizeCapability(), "4096")
            .with(crate::c::tile_size::tile_size(), "64")
            .with(crate::c::thread_count::thread_count(), "12");
        cfg.shared_capabilities = own_caps();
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
        assert!(result.is_ok(), "{device:?}");
    }
    let mut cfg = configSubengine("x", DeviceHandle::Gpu(0));
    cfg.own_capabilities = own_caps()
        .with(crate::c::batch_size_capability::batch_sizeCapability(), "8")
        .with(crate::c::operands::operands(), "fp128");
    assert!(invalid_text(config_error(cfg)).contains("reference"));
}
