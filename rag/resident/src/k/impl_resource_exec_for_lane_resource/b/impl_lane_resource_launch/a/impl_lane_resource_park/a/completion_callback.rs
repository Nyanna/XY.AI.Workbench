use crate::a::slot_gpu::SlotGpu;
use crate::b::subengine_notifier::SubengineNotifier;
use std::sync::Arc;

/// Callback to be run at the end of the stream. Single use. `submit` already registers one with
/// the lane's stream if the stream supports it; firing this one as well is harmless.
pub(crate) struct CompletionCallback {
    pub(crate) slot: Arc<SlotGpu>,
    pub(crate) notifier: SubengineNotifier,
}

#[cfg(test)]
#[path = "test/completion_callback.rs"]
mod tests;
