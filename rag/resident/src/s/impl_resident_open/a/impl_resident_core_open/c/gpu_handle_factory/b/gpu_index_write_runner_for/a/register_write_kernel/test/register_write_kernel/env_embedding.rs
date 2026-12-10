use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::log_embedding::LogEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_compiler_embedding::MockCompilerEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_launcher_embedding::MockLauncherEmbedding;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

pub(crate) struct EnvEmbedding {
    pub(crate) register: KernelRegister,
    pub(crate) compiler: Arc<MockCompilerEmbedding>,
    pub(crate) launcher: MockLauncherEmbedding,
    pub(crate) log: LogEmbedding,
    pub(crate) ready: Arc<AtomicBool>,
    pub(crate) syncs: Arc<AtomicUsize>,
}
