#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::counter_cpu::COUNTERCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::temp_dir_cpu::TempDirCpu;
use std::sync::atomic::Ordering;

impl TempDirCpu {
    pub(crate) fn new() -> TempDirCpu {
        let n = COUNTERCpu.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir()
            .join(format!("cpu_subengine_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        TempDirCpu(path)
    }
}
