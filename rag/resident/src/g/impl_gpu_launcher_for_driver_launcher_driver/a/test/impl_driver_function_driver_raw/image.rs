use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::a::compute_capability::ComputeCapability;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::impl_driver_function_driver_raw::tests::dirs_driver_loader::DIRSDriverLoader;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::c::kernel_compiler::KernelCompiler;
use crate::c::module_loader::ModuleLoader;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::impl_driver_function_driver_raw::tests::probe_driver::PROBEDriver;
use std::string::ToString;
use std::sync::atomic::Ordering;

pub(crate) fn image(loader: &DriverLoaderDriver, kind: CodeKind) -> CodeImage {
    let dir = std::env::temp_dir()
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
    let _ = std::fs::remove_dir_all(&dir);
    image
}
