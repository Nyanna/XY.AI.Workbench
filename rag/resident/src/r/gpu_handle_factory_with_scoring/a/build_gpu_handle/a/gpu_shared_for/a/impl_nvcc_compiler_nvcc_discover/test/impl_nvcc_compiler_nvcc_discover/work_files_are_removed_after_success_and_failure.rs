use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::compiler::compiler;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::entries_nvcc::entriesNvcc;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::request_nvcc::requestNvcc;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::work_dir::work_dir;
use crate::a::code_kind::CodeKind::Ptx;
use std::fs::remove_dir_all;
use std::string::ToString;

#[test]
fn work_files_are_removed_after_success_and_failure() {
    let dir = work_dir();
    let compiler = compiler(&dir);
    assert!(! dir.exists());
    compiler.compile(&requestNvcc(Ptx)).unwrap();
    assert_eq!(entriesNvcc(& dir), 0);
    let mut bad = requestNvcc(Ptx);
    bad.source = "broken".to_string();
    assert!(compiler.compile(& bad).is_err());
    assert_eq!(entriesNvcc(& dir), 0);
    let _ = remove_dir_all(&dir);
}
