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
use std::string::String;

#[test]
fn ptx_image_contains_the_entry() {
    let dir = work_dir();
    let image = compiler(&dir).compile(&requestNvcc(CodeKind::Ptx)).unwrap();
    assert_eq!(image.kind, CodeKind::Ptx);
    let text = String::from_utf8(image.bytes).unwrap();
    assert!(text.contains(".entry probe"), "{text}");
    assert!(text.contains(".target sm_75"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}
