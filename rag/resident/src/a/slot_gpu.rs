use std::sync::atomic::AtomicU8;

/// Per-submission state shared between the tracker and the callback.
/// It holds only the atomic state so the callback never owns GPU resources.
pub(crate) struct SlotGpu {
    pub(crate) state: AtomicU8,
}
