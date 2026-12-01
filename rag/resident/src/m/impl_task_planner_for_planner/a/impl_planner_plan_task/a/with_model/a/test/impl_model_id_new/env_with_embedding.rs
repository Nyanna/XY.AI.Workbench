#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::call_embedding::CallEmbedding;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::log_embedding::LogEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_compiler_embedding::MockCompilerEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_launcher_embedding::MockLauncherEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_loader_embedding::MockLoaderEmbedding;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::i::register_write_kernel::register_write_kernel::register_write_kernel;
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
