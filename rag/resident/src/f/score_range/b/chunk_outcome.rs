use crate::f::score_range::a::stop_reason::StopReason;
use crate::a::workspace::Workspace;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;
use std::option::Option;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ChunkOutcome {
    pub(crate) done_slots: u32,
    pub(crate) rest: Workspace,
    pub(crate) stop: Option<StopReason>,
}
