use crate::q::cpu_handle_factory_with_scoring::a::cpu_subengine_config::CpuSubengineConfig;

pub(crate) fn configCpu() -> CpuSubengineConfig {
    CpuSubengineConfig::new("cpu0")
}
