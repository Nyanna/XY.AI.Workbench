use crate::j::cpu_subengine::CpuSubengine;
use crate::a::cpu_topology::CpuTopology;

impl CpuSubengine {
    pub(crate) fn topology(&self) -> &CpuTopology {
        &self.topology
    }
}
