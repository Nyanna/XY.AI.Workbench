use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
#[cfg(test)]
use crate::c::kernel_compiler::tests::compiler::compiler;
#[cfg(test)]
use crate::c::kernel_compiler::tests::entries_nvcc::entriesNvcc;
#[cfg(test)]
use crate::c::kernel_compiler::tests::request_nvcc::requestNvcc;
#[cfg(test)]
use crate::c::kernel_compiler::tests::work_dir::work_dir;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn parallel_compiles_of_one_file_name_do_not_clash() {
    let dir = work_dir();
    let compiler = compiler(&dir);
    let images: Vec<CodeImage> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| compiler.compile(&requestNvcc(CodeKind::Ptx)).unwrap()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert!(images.iter().all(| i | i.bytes == images[0].bytes));
    assert_eq!(entriesNvcc(& dir), 0);
    let _ = std::fs::remove_dir_all(&dir);
}
