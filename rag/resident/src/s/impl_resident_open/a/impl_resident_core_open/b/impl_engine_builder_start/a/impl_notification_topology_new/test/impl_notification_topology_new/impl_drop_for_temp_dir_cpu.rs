use std::fs::remove_dir_all;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use std::ops::Drop;

impl Drop for TempDirCpu {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
