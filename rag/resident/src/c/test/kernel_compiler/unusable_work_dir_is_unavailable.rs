use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
#[cfg(test)]
use crate::c::kernel_compiler::tests::dirs_nvcc::DIRSNvcc;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
#[cfg(test)]
use crate::c::kernel_compiler::tests::request_nvcc::requestNvcc;
use std::result::Result::Err;
use std::sync::atomic::Ordering;

#[test]
fn unusable_work_dir_is_unavailable() {
    let file = std::env::temp_dir()
        .join(
            format!(
                "xy_nvcc_compiler_file_{}_{}", std::process::id(), DIRSNvcc.fetch_add(1,
                                                                                      Ordering::SeqCst)
            ),
        );
    std::fs::write(&file, b"x").unwrap();
    let result = NvccCompilerNvcc::new("nvcc", &file).compile(&requestNvcc(CodeKind::Ptx));
    assert!(matches!(result, Err(CompilerError::Unavailable(_))));
    let _ = std::fs::remove_file(&file);
}
