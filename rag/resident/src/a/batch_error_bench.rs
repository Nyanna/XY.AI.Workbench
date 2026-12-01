use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BatchErrorBench {
    NotNumeric { value: String },
    Zero,
    TooLarge { value: String, max: usize },
    Ambiguous { count: usize },
}
