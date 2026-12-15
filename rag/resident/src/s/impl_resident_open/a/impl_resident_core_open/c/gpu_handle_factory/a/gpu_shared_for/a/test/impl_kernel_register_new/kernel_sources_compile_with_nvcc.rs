use crate::b::compile_request::CompileRequest;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::find_nvcc_gpu::find_nvccGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::requested_sources::requested_sources;
use std::iter::Iterator;
use std::string::String;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::fs::write;
use std::process::Command;

#[test]
fn kernel_sources_compile_with_nvcc() {
    let nvcc = find_nvccGpu().unwrap();
    let dir = temp_dir()
        .join(format!("xy_gpu_kernel_nvcc_{}", std::process::id()));
    let _ = remove_dir_all(&dir);
    create_dir_all(&dir).unwrap();
    for (i, req) in requested_sources::<384>().iter().enumerate() {
        let src = dir.join(format!("k{i}.cu"));
        let out = dir.join(format!("k{i}.cubin"));
        write(&src, &req.source).unwrap();
        let result = Command::new(&nvcc)
            .arg("-cubin")
            .arg("-arch=sm_75")
            .arg("-o")
            .arg(&out)
            .arg(&src)
            .output()
            .unwrap();
        assert!(
            result.status.success(), "nvcc failed for {}: {}", req.file_name,
            String::from_utf8_lossy(& result.stderr)
        );
    }
    let _ = remove_dir_all(&dir);
}
