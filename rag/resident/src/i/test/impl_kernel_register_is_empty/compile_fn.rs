use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result;

pub(crate) type CompileFn = dyn Fn(
    &CompileRequest,
) -> Result<CodeImage, CompilerError> + Send + Sync;
