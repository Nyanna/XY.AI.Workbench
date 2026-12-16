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
use std::cmp::PartialEq;
use std::fs::remove_dir_all;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::thread::scope as thread_scope;
use std::vec::Vec;

#[test]
fn parallel_compiles_of_one_file_name_do_not_clash() {
    let dir = work_dir();
    let compiler = compiler(&dir);
    let images: Vec<CodeImage> = thread_scope(|scope| {
        let handles: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| compiler.compile(&requestNvcc(Ptx)).unwrap()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert!(images.iter().all(| i | i.bytes == images[0].bytes));
    assert_eq!(entriesNvcc(& dir), 0);
    let _ = remove_dir_all(&dir);
}
