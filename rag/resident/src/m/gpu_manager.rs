use crate::l::inner_state::InnerState;
use std::sync::Arc;

/// Memory manager of one index. All methods take `&self` and may be called from any thread.
pub(crate) struct GpuManager {
    pub(crate) inner: Arc<InnerState>,
}

#[cfg(test)]
#[path = "test/gpu_manager.rs"]
mod tests;
