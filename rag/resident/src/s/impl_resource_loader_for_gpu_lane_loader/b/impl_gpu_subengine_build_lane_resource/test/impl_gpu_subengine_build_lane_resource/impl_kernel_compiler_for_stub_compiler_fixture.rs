use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::stub_compiler_fixture::StubCompilerFixture;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::code_kind::CodeKind::Ptx;

impl KernelCompiler for StubCompilerFixture {
    fn compile(&self, _req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        Ok(CodeImage {
            kind: Ptx,
            bytes: vec![0],
        })
    }
}
