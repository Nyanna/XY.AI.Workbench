use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::h::mapping_store::MappingStore;
use crate::m::slot_updates::SlotUpdates;
use crate::d::update_queue::UpdateQueue;
use std::clone::Clone;
use std::sync::Arc;

impl GpuManager {
    pub(crate) fn slot_updates(&self) -> SlotUpdates {
        SlotUpdates {
            updates: Arc::clone(self.inner.services.updates()),
            store: Arc::clone(self.inner.services.mapping_store()),
            inner: Arc::clone(&self.inner),
        }
    }
}
