use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

/// Sockets -> cores (resources) -> lanes. A lane is one thread of the processor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CpuTopology {
    pub(crate) sockets: Vec<Vec<usize>>,
}
