use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::mock_compiler_kernel_scoring::MockCompilerKernelScoring;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;

impl KernelCompiler for MockCompilerKernelScoring {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        self.requests.lock().unwrap().push(req.clone());
        Ok(CodeImage {
            kind: req.kind,
            bytes: vec![0],
        })
    }
}
