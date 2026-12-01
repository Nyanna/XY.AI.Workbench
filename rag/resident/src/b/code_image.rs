use crate::a::code_kind::CodeKind;
use std::clone::Clone;
use std::vec::Vec;

#[derive(Debug, Clone)]
pub(crate) struct CodeImage {
    pub(crate) kind: CodeKind,
    pub(crate) bytes: Vec<u8>,
}
