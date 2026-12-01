use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResourceStatus {
    pub(crate) available: bool,
    pub(crate) loaded: bool,
}
