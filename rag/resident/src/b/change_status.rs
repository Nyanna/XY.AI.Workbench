use crate::a::change_error::ChangeError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChangeStatus {
    Pending,
    Applied,
    Failed(ChangeError),
    Cancelled,
}
