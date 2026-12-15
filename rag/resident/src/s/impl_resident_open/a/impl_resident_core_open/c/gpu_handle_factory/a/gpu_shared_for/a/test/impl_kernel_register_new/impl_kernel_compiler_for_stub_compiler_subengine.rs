use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stub_compiler_subengine::StubCompilerSubengine;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::code_kind::CodeKind::Ptx;

impl KernelCompiler for StubCompilerSubengine {
    fn compile(&self, _req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        Ok(CodeImage {
            kind: Ptx,
            bytes: vec![0],
        })
    }
}
