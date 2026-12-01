use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::stub_compiler_fixture::StubCompilerFixture;
use std::result::Result::Ok;
use std::result::Result;

impl KernelCompiler for StubCompilerFixture {
    fn compile(&self, _req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        Ok(CodeImage {
            kind: CodeKind::Ptx,
            bytes: vec![0],
        })
    }
}
