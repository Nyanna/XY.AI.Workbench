use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::stub_compiler_subengine::StubCompilerSubengine;
use crate::a::code_kind::CodeKind::Ptx;
use std::result::Result::Ok;
use std::result::Result;

impl KernelCompiler for StubCompilerSubengine {
    fn compile(&self, _req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        Ok(CodeImage {
            kind: Ptx,
            bytes: vec![0],
        })
    }
}
