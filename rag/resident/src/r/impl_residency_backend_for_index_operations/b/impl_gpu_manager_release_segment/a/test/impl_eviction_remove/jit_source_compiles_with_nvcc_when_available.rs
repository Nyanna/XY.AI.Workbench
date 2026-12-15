use crate::b::compile_request::CompileRequest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::captured_source::captured_source;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::find_nvcc_embedding::find_nvccEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::scratch_dir_scratch::scratch_dirScratch;
use std::fs::remove_dir_all;
use std::fs::write;
use std::option::Option::Some;
use std::process::Command;
use std::string::String;

#[test]
fn jit_source_compiles_with_nvcc_when_available() {
    let Some(nvcc) = find_nvccEmbedding() else {
        return;
    };
    let dir = scratch_dirScratch("ptx");
    for dim in [1u32, 33, 384] {
        let req = captured_source(dim);
        let src = dir.join(format!("write_{dim}.cu"));
        write(&src, &req.source).unwrap();
        let out = Command::new(&nvcc)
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
    let _ = remove_dir_all(&dir);
}
