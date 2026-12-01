#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use std::path::PathBuf;

impl TempDirCpu {
    pub(crate) fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
