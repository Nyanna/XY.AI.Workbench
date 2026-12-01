use crate::a::cpu_topology::CpuTopology;
use std::iter::Iterator;

impl CpuTopology {
    pub(crate) fn lane_count(&self) -> usize {
        self.sockets.iter().flatten().sum()
    }
}

#[cfg(test)]
#[path = "test/impl_cpu_topology_lane_count.rs"]
mod tests;
