use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepError {
    OutputAlreadySet,
    Advance(AdvanceError),
}
