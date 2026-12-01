use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
#[cfg(test)]
use crate::c::kernel_compiler::tests::compiler::compiler;
#[cfg(test)]
use crate::c::kernel_compiler::tests::request_nvcc::requestNvcc;
#[cfg(test)]
use crate::c::kernel_compiler::tests::work_dir::work_dir;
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
