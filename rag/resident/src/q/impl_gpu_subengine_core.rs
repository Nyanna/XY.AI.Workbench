use crate::p::gpu_subengine::GpuSubengine;
use crate::i::subengine_core::SubengineCore;
use std::sync::Arc;

impl GpuSubengine {
    pub(crate) fn core(&self) -> &Arc<SubengineCore> {
        &self.core
    }
}
