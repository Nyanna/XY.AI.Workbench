use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::request_nvcc::requestNvcc;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::work_dir::work_dir;
use std::fs::remove_dir_all;
use std::result::Result::Err;

#[test]
fn missing_compiler_is_unavailable() {
    let dir = work_dir();
    let missing = NvccCompilerNvcc::new("/nonexistent/bin/nvcc", &dir);
    assert!(
        matches!(missing.compile(& requestNvcc(CodeKind::Ptx)),
        Err(CompilerError::Unavailable(_)))
    );
    let _ = remove_dir_all(&dir);
}
