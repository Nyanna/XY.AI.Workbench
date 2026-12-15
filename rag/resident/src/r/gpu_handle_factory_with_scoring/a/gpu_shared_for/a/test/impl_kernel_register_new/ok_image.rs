use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn ok_image(req: &CompileRequest) -> Result<CodeImage, CompilerError> {
    Ok(CodeImage {
        kind: req.kind,
        bytes: vec![1, 2, 3],
    })
}
