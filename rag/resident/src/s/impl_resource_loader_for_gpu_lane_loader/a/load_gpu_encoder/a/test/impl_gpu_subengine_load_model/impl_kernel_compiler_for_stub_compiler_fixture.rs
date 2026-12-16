use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::stub_compiler_fixture::StubCompilerFixture;
use crate::a::code_kind::CodeKind::Ptx;
use std::result::Result::Ok;
use std::result::Result;

impl KernelCompiler for StubCompilerFixture {
    fn compile(&self, _req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        Ok(CodeImage {
            kind: Ptx,
            bytes: vec![0],
        })
    }
}
