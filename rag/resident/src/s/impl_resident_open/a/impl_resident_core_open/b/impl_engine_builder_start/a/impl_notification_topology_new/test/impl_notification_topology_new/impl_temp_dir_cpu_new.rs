use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::counter_cpu::COUNTERCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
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
