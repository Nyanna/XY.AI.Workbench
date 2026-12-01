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
use std::ops::Index;

#[test]
fn cubin_image_is_an_elf_file() {
    let dir = work_dir();
    let image = compiler(&dir).compile(&requestNvcc(CodeKind::Cubin)).unwrap();
    assert_eq!(image.kind, CodeKind::Cubin);
    assert_eq!(& image.bytes[..4], & [0x7f, b'E', b'L', b'F']);
    let _ = std::fs::remove_dir_all(&dir);
}
