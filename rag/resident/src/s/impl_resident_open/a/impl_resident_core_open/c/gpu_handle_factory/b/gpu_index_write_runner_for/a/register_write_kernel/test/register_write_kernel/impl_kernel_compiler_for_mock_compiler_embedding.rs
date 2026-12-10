use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_compiler_embedding::MockCompilerEmbedding;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl KernelCompiler for MockCompilerEmbedding {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        self.requests.lock().unwrap().push(req.clone());
        match &self.fail {
            Some(e) => Err(e.clone()),
            None => {
                Ok(CodeImage {
                    kind: req.kind,
                    bytes: vec![0],
                })
            }
        }
    }
}
