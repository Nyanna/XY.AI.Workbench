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
fn file_names_with_paths_are_rejected() {
    let dir = work_dir();
    let compiler = compiler(&dir);
    for name in ["", ".", "..", "../probe.cu", "a/probe.cu", "a\\probe.cu"] {
        let mut req = requestNvcc(CodeKind::Ptx);
        req.file_name = name.to_string();
        assert!(
            matches!(compiler.compile(& req), Err(CompilerError::Failed { .. })),
            "name {name:?}"
        );
    }
    assert!(! dir.exists());
}
