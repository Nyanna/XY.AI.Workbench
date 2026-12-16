use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::null_compiler::NullCompiler;
use std::result::Result::Ok;
use std::result::Result;

impl KernelCompiler for NullCompiler {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        Ok(CodeImage {
            kind: req.kind,
            bytes: vec![1],
        })
    }
}
