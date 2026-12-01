use crate::i::cpu_manager::CpuManager;
use crate::j::cpu_subengine::CpuSubengine;

impl CpuSubengine {
    pub(crate) fn manager(&self) -> &CpuManager {
        &self.manager
    }
}
