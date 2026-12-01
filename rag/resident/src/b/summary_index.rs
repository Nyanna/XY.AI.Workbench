use crate::a::node_id::NodeId;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::cmp::PartialEq;

/// Summary of a node (centroid access).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SummaryIndex {
    pub(crate) node: NodeId,
    pub(crate) centroid: SharedBytes,
    pub(crate) count: u64,
    pub(crate) stamp: Stamp,
}
