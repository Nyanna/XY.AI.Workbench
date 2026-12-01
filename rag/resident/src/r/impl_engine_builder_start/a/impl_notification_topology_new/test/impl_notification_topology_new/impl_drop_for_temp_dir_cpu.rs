#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use std::ops::Drop;

impl Drop for TempDirCpu {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
