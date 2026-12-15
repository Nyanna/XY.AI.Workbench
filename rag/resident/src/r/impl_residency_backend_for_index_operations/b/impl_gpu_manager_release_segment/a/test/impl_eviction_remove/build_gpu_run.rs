use crate::b::compile_request::CompileRequest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::gpu_run::GpuRun;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::harness_embedding::HARNESSEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::captured_source::captured_source;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::find_nvcc_embedding::find_nvccEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::scratch_dir_scratch::scratch_dirScratch;
use std::fs::write;
use std::option::Option::Some;
use std::option::Option;
use std::process::Command;
use std::string::String;

pub(crate) fn build_gpu_run(dim: u32, tag: &str) -> Option<GpuRun> {
    let nvcc = find_nvccEmbedding()?;
    let dir = scratch_dirScratch(tag);
    let req = captured_source(dim);
    let src = dir.join("run.cu");
    write(&src, format!("{}\n{}", req.source, HARNESSEmbedding)).unwrap();
    let exe = dir.join("run");
    let out = Command::new(nvcc)
        .arg(format!("-arch={}", req.arch))
        .arg("-o")
        .arg(&exe)
        .arg(&src)
        .output()
        .unwrap();
    assert!(
        out.status.success(), "nvcc failed: {}", String::from_utf8_lossy(& out.stderr)
    );
    Some(GpuRun { exe, dir })
}
