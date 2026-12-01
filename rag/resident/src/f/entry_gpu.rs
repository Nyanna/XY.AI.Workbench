use crate::d::event::Event;
use crate::e::lane::Lane;
use crate::a::slot_gpu::SlotGpu;
use std::sync::Arc;

pub(crate) struct EntryGpu {
    pub(crate) slot: Arc<SlotGpu>,
    pub(crate) lane: Lane,
    pub(crate) event: Event,
    pub(crate) tag: u64,
}
