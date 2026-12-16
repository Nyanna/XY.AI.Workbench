use crate::i::cpu_manager::CpuManager;
use std::default::Default;

impl CpuManager {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}
