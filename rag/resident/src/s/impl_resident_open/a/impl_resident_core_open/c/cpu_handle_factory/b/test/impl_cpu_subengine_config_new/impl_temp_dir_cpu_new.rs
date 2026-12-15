use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::counter_cpu::COUNTERCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::temp_dir_cpu::TempDirCpu;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::sync::atomic::Ordering::SeqCst;

impl TempDirCpu {
    pub(crate) fn new() -> TempDirCpu {
        let n = COUNTERCpu.fetch_add(1, SeqCst);
        let path = temp_dir()
            .join(format!("cpu_subengine_{}_{n}", std::process::id()));
        create_dir_all(&path).unwrap();
        TempDirCpu(path)
    }
}
