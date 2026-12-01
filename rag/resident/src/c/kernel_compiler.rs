use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

pub(crate) trait KernelCompiler: Send + Sync {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError>;
}

#[cfg(test)]
#[path = "test/kernel_compiler.rs"]
mod tests;
