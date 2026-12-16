use std::fs::write;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run::GpuRun;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::build_gpu_run::build_gpu_run;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::string::ToString;

pub(crate) fn gpu_run(dim: u32, tag: &str) -> Option<GpuRun> {
    let run = build_gpu_run(dim, tag);
    if let Some(r) = &run {
        write(r.dir.join("dim"), dim.to_string()).unwrap();
    }
    run
}
