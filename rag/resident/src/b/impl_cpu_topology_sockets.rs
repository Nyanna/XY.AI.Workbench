use crate::a::cpu_topology::CpuTopology;

impl CpuTopology {
    pub(crate) fn sockets(&self) -> usize {
        self.sockets.len()
    }
}
