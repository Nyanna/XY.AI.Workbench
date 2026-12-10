use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::compiler::compiler;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::entries_nvcc::entriesNvcc;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::request_nvcc::requestNvcc;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::work_dir::work_dir;
use std::string::ToString;

#[test]
fn work_files_are_removed_after_success_and_failure() {
    let dir = work_dir();
    let compiler = compiler(&dir);
    assert!(! dir.exists());
    compiler.compile(&requestNvcc(CodeKind::Ptx)).unwrap();
    assert_eq!(entriesNvcc(& dir), 0);
    let mut bad = requestNvcc(CodeKind::Ptx);
    bad.source = "broken".to_string();
    assert!(compiler.compile(& bad).is_err());
    assert_eq!(entriesNvcc(& dir), 0);
    let _ = std::fs::remove_dir_all(&dir);
}
