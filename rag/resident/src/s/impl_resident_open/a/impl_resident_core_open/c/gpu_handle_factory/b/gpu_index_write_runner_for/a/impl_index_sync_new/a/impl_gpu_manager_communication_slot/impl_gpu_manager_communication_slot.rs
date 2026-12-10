use crate::l::communication_slot::CommunicationSlot;
use crate::b::device_readback::DeviceReadback;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::d::index::Index;
use crate::l::inner_state::InnerState;
use crate::m::mirrored_index::MirroredIndex;
use crate::c::queue_consumer::QueueConsumer;
use crate::d::residency_directory::ResidencyDirectory;
use crate::m::slot_updates::SlotUpdates;
use crate::e::update_applier::UpdateApplier;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::Mutex;

impl GpuManager {
    /// Communication slot of this index. Kernel-written slots announced through the queue are read
    /// back and written into `base` through the mirror, so that each slot is bound with the stamp
    /// of its own write.
    pub(crate) fn communication_slot(
        &self,
        consumer: QueueConsumer,
        readback: Arc<dyn DeviceReadback>,
        base: Arc<dyn Index>,
    ) -> CommunicationSlot {
        let updates: Arc<Mutex<dyn UpdateApplier>> = Arc::new(Mutex::new(self.slot_updates()));
        let mut slot = CommunicationSlot::new(
            consumer,
            readback,
            self.segment_directory(),
            self.mapping_source(),
            updates,
            Arc::clone(self.inner.services.residency()),
        );
        slot.attach_index(Arc::new(MirroredIndex { inner: Arc::clone(&self.inner), base }));
        slot
    }
}
