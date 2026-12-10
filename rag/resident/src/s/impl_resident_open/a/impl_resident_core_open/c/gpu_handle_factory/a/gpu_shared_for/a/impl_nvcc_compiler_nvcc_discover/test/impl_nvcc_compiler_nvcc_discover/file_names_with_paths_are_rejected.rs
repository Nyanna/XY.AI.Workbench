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
