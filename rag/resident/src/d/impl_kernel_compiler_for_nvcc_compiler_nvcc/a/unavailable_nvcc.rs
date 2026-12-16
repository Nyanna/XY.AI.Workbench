use crate::a::compiler_error::CompilerError;
use crate::a::compiler_error::CompilerError::Unavailable;
use std::string::ToString;

pub(crate) fn unavailableNvcc(e: impl ToString) -> CompilerError {
    Unavailable(e.to_string())
}
