use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::temp_dir_cpu::TempDirCpu;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl Drop for TempDirCpu {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
