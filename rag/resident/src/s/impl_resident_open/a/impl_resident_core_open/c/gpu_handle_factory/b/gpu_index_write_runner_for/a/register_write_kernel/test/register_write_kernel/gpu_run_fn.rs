#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run::GpuRun;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::build_gpu_run::build_gpu_run;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::string::ToString;

pub(crate) fn gpu_run(dim: u32, tag: &str) -> Option<GpuRun> {
    let run = build_gpu_run(dim, tag);
    match &run {
        Some(r) => std::fs::write(r.dir.join("dim"), dim.to_string()).unwrap(),
        None => eprintln!("skipped: nvcc not found"),
    }
    run
}
