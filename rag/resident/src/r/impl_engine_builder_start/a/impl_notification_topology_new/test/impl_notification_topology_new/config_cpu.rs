use crate::c::cpu_error::CpuError;
use crate::d::cpu_subengine_config::CpuSubengineConfig;
pub(crate) fn configCpu() -> CpuSubengineConfig {
    CpuSubengineConfig::new("cpu0")
}
