use crate::a::node_id::NodeId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ResidentLoadStrategy {
    Summary(NodeId),
    Segment(u64),
}
