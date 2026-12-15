use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::compiler::compiler;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::request_nvcc::requestNvcc;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::work_dir::work_dir;
use std::string::String;
use crate::a::code_kind::CodeKind::Ptx;
use std::fs::remove_dir_all;

#[test]
fn ptx_image_contains_the_entry() {
    let dir = work_dir();
    let image = compiler(&dir).compile(&requestNvcc(Ptx)).unwrap();
    assert_eq!(image.kind, CodeKind::Ptx);
    let text = String::from_utf8(image.bytes).unwrap();
    assert!(text.contains(".entry probe"), "{text}");
    assert!(text.contains(".target sm_75"), "{text}");
    let _ = remove_dir_all(&dir);
}
