#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::call_embedding::CallEmbedding;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::log_embedding::LogEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_compiler_embedding::MockCompilerEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_launcher_embedding::MockLauncherEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_loader_embedding::MockLoaderEmbedding;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::register_write_kernel;
use std::clone::Clone;
use std::option::Option;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) fn env_withEmbedding(
    device: DeviceHandle,
    register_kernel: bool,
    compile_fail: Option<CompilerError>,
    launch_fail: Option<&str>,
) -> EnvEmbedding {
    let compiler = Arc::new(MockCompilerEmbedding {
        requests: Mutex::new(Vec::new()),
        fail: compile_fail,
    });
    let register = KernelRegister::new(
        device,
        compiler.clone(),
        Arc::new(MockLoaderEmbedding),
        library_kernel_source(),
    );
    if register_kernel {
        register_write_kernel(&register).unwrap();
    }
    let log: LogEmbedding = Arc::new(Mutex::new(Vec::new()));
    EnvEmbedding {
        register,
        compiler,
        launcher: MockLauncherEmbedding {
            calls: Mutex::new(Vec::new()),
            fail: launch_fail.map(str::to_string),
            log: log.clone(),
        },
        log,
        ready: Arc::new(AtomicBool::new(false)),
        syncs: Arc::new(AtomicUsize::new(0)),
    }
}
