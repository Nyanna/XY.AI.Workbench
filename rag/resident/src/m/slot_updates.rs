use crate::l::inner_state::InnerState;
use crate::h::mapping_store::MappingStore;
use crate::d::update_queue::UpdateQueue;
use std::sync::Arc;

/// Update-queue adapter for the Communication-Slot; the only caller of `UpdateQueue::apply`.
pub(crate) struct SlotUpdates {
    pub(crate) updates: Arc<UpdateQueue>,
    pub(crate) store: Arc<MappingStore>,
    pub(crate) inner: Arc<InnerState>,
}
