use crate::a::validity_kind::ValidityKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Validity {
    pub(crate) kind: ValidityKind,
    pub(crate) text: String,
}
