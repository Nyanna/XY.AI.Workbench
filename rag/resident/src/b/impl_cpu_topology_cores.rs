use crate::a::cpu_topology::CpuTopology;
use std::iter::Iterator;
use std::vec::Vec;

impl CpuTopology {
    pub(crate) fn cores(&self) -> usize {
        self.sockets.iter().map(Vec::len).sum()
    }
}
