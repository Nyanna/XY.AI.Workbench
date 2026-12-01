use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, PartialEq)]
pub(crate) struct NoClone(pub(crate) String);
