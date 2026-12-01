use crate::c::cpu_error::CpuError;
use crate::d::cpu_subengine_config::CpuSubengineConfig;
use crate::a::cpu_topology::CpuTopology;

pub(crate) fn configCpu() -> CpuSubengineConfig {
    CpuSubengineConfig::new("cpu0", CpuTopology::single_socket(2, 2).unwrap())
}
