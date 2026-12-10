use crate::b::compile_request::CompileRequest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::captured_source::captured_source;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::find_nvcc_embedding::find_nvccEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::scratch_dir_scratch::scratch_dirScratch;
use std::option::Option::Some;
use std::string::String;

#[test]
fn jit_source_compiles_with_nvcc_when_available() {
    let Some(nvcc) = find_nvccEmbedding() else {
        eprintln!("skipped: nvcc not found");
        return;
    };
    let dir = scratch_dirScratch("ptx");
    for dim in [1u32, 33, 384] {
        let req = captured_source(dim);
        let src = dir.join(format!("write_{dim}.cu"));
        std::fs::write(&src, &req.source).unwrap();
        let out = std::process::Command::new(&nvcc)
            .arg("-ptx")
            .arg(format!("-arch={}", req.arch))
            .arg("-o")
            .arg(dir.join("out.ptx"))
            .arg(&src)
            .output()
            .unwrap();
        assert!(
            out.status.success(), "nvcc failed: {}", String::from_utf8_lossy(& out
            .stderr)
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
