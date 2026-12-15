use crate::b::compile_request::CompileRequest;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run::GpuRun;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::harness_embedding::HARNESSEmbedding;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::captured_source::captured_source;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::find_nvcc_embedding::find_nvccEmbedding;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::scratch_dir_scratch::scratch_dirScratch;
use std::option::Option::Some;
use std::option::Option;
use std::string::String;
use std::fs::write;
use std::process::Command;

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
