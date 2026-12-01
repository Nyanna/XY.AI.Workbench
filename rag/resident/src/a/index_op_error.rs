use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum IndexOpError {
    ArenaExhausted { requested: u64, available: u64 },
    Transfer(String),
}
