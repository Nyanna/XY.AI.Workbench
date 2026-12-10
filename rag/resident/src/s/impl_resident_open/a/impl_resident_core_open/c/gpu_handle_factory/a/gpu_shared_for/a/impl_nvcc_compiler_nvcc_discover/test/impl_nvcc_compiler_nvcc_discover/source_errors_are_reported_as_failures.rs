use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::compiler::compiler;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::request_nvcc::requestNvcc;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::work_dir::work_dir;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn source_errors_are_reported_as_failures() {
    let dir = work_dir();
    let mut req = requestNvcc(CodeKind::Ptx);
    req.source = "this is not cuda".to_string();
    assert!(matches!(compiler(& dir).compile(& req), Err(CompilerError::Failed { .. })));
    let _ = std::fs::remove_dir_all(&dir);
}
