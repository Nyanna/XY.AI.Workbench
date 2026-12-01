use crate::j::cpu_subengine::CpuSubengine;
use crate::i::subengine_core::SubengineCore;
use std::sync::Arc;

impl CpuSubengine {
    pub(crate) fn core(&self) -> &Arc<SubengineCore> {
        &self.core
    }
}
