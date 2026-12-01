use crate::b::event_error::EventError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LaneError {
    NoStreamBackend,
    Record(EventError),
}
