use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepError {
    OutputAlreadySet,
    Advance(AdvanceError),
}
