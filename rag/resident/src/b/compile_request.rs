use crate::a::code_kind::CodeKind;
use std::clone::Clone;
use std::string::String;

#[derive(Debug, Clone)]
pub(crate) struct CompileRequest {
    pub(crate) file_name: String,
    pub(crate) source: String,
    pub(crate) arch: String,
    pub(crate) kind: CodeKind,
}
