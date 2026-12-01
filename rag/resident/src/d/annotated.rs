use crate::c::combination::Combination;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Annotated {
    pub(crate) combination: Combination,
    pub(crate) reason: String,
}
