use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::compiler::compiler;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::request_nvcc::requestNvcc;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::work_dir::work_dir;
use crate::a::code_kind::CodeKind::Ptx;
use std::fs::remove_dir_all;
use std::string::String;

#[test]
fn ptx_image_contains_the_entry() {
    let dir = work_dir();
    let image = compiler(&dir).compile(&requestNvcc(Ptx)).unwrap();
    assert_eq!(image.kind, Ptx);
    let text = String::from_utf8(image.bytes).unwrap();
    assert!(text.contains(".entry probe"), "{text}");
    assert!(text.contains(".target sm_75"), "{text}");
    let _ = remove_dir_all(&dir);
}
