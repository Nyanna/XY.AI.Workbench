use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProbeError {
    Failed(String),
    Rejected(String),
    Interrupted,
    Unavailable,
    Fatal(String),
}
