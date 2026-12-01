use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
#[cfg(test)]
use crate::c::kernel_compiler::tests::request_nvcc::requestNvcc;
#[cfg(test)]
use crate::c::kernel_compiler::tests::work_dir::work_dir;
use std::result::Result::Err;

#[test]
fn missing_compiler_is_unavailable() {
    let dir = work_dir();
    let missing = NvccCompilerNvcc::new("/nonexistent/bin/nvcc", &dir);
    assert!(
        matches!(missing.compile(& requestNvcc(CodeKind::Ptx)),
        Err(CompilerError::Unavailable(_)))
    );
    let _ = std::fs::remove_dir_all(&dir);
}
