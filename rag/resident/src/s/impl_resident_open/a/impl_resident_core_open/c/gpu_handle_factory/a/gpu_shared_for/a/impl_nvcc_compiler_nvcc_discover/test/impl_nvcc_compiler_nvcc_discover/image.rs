use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::a::compute_capability::ComputeCapability;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::dirs_driver_loader::DIRSDriverLoader;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::c::kernel_compiler::KernelCompiler;
use crate::c::module_loader::ModuleLoader;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::probe_driver::PROBEDriver;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::remove_dir_all;

pub(crate) fn image(loader: &DriverLoaderDriver, kind: CodeKind) -> CodeImage {
    let dir = temp_dir()
        .join(
            format!(
                "xy_driver_loader_{}_{}", std::process::id(), DIRSDriverLoader.fetch_add(1,
                                                                                         Ordering::SeqCst)
            ),
        );
    let compiler = NvccCompilerNvcc::discover(&dir)
        .unwrap_or_else(|| NvccCompilerNvcc::new("/usr/local/cuda-13.3/bin/nvcc", &dir));
    let arch = loader.device_capability().unwrap().jit_arch();
    let image = compiler
        .compile(
            &CompileRequest {
                file_name: "probe.cu".to_string(),
                source: PROBEDriver.to_string(),
                arch,
                kind,
            },
        )
        .unwrap();
    let _ = remove_dir_all(&dir);
    image
}
