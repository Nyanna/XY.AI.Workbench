use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::dirs_nvcc::DIRSNvcc;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::request_nvcc::requestNvcc;
use std::result::Result::Err;
use std::sync::atomic::Ordering;
use crate::a::code_kind::CodeKind::Ptx;
use std::env::temp_dir;
use std::fs::remove_file;
use std::fs::write;

#[test]
fn unusable_work_dir_is_unavailable() {
    let file = temp_dir()
        .join(
            format!(
                "xy_nvcc_compiler_file_{}_{}", std::process::id(), DIRSNvcc.fetch_add(1,
                                                                                      Ordering::SeqCst)
            ),
        );
    write(&file, b"x").unwrap();
    let result = NvccCompilerNvcc::new("nvcc", &file).compile(&requestNvcc(Ptx));
    assert!(matches!(result, Err(CompilerError::Unavailable(_))));
    let _ = remove_file(&file);
}
