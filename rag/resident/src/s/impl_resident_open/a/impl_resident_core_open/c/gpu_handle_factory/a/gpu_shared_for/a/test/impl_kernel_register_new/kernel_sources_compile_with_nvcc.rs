use crate::b::compile_request::CompileRequest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::find_nvcc_gpu::find_nvccGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::requested_sources::requested_sources;
use std::iter::Iterator;
use std::string::String;

#[test]
fn kernel_sources_compile_with_nvcc() {
    let nvcc = find_nvccGpu().unwrap();
    let dir = std::env::temp_dir()
        .join(format!("xy_gpu_kernel_nvcc_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (i, req) in requested_sources::<384>().iter().enumerate() {
        let src = dir.join(format!("k{i}.cu"));
        let out = dir.join(format!("k{i}.cubin"));
        std::fs::write(&src, &req.source).unwrap();
        let result = std::process::Command::new(&nvcc)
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
    let _ = std::fs::remove_dir_all(&dir);
}
