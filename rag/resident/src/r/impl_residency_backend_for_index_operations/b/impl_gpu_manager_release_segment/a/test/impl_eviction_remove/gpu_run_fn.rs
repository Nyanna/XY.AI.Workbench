use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::gpu_run::GpuRun;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::build_gpu_run::build_gpu_run;
use std::fs::write;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::string::ToString;

pub(crate) fn gpu_run(dim: u32, tag: &str) -> Option<GpuRun> {
    let run = build_gpu_run(dim, tag);
    match &run {
        Some(r) => write(r.dir.join("dim"), dim.to_string()).unwrap(),
        None => (),
    }
    run
}
