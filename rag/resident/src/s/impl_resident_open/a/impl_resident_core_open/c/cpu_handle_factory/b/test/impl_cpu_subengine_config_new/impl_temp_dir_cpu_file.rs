#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::temp_dir_cpu::TempDirCpu;
use std::path::PathBuf;

impl TempDirCpu {
    pub(crate) fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
