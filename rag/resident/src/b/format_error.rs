use crate::a::mismatch::Mismatch;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FormatError {
    SchemaIncompatible { mismatches: Vec<Mismatch> },
    ColumnSchemaMismatch { expected: String, found: String },
    TokenizerDefinition(String),
}
