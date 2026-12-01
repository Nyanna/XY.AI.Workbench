use crate::c::cpu_error::CpuError;
use crate::a::cpu_topology::CpuTopology;
use std::result::Result;

impl CpuTopology {
    pub(crate) fn single_socket(cores: usize, lanes_per_core: usize) -> Result<Self, CpuError> {
        Self::new(vec![vec![lanes_per_core; cores]])
    }
}
