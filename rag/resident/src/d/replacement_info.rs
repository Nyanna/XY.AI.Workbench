use crate::c::segment::Segment;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReplacementInfo {
    pub(crate) old: Segment,
    pub(crate) new: Segment,
}
