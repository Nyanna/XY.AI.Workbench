use crate::l::communication_slot::CommunicationSlot;
use crate::b::device_readback::DeviceReadback;
use crate::b::embedding_write::EmbeddingWrite;
use crate::k::mapping_source::MappingSource;
use crate::c::queue_consumer::QueueConsumer;
use crate::d::residency_directory::ResidencyDirectory;
use crate::g::segment_directory::SegmentDirectory;
use crate::e::update_applier::UpdateApplier;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl CommunicationSlot {
    pub(crate) fn new(
        consumer: QueueConsumer,
        readback: Arc<dyn DeviceReadback>,
        dir: Arc<dyn SegmentDirectory>,
        mapping: Arc<dyn MappingSource>,
        updates: Arc<Mutex<dyn UpdateApplier>>,
        residency: Arc<Mutex<ResidencyDirectory>>,
    ) -> CommunicationSlot {
        CommunicationSlot {
            consumer,
            readback,
            dir,
            mapping,
            updates,
            residency,
            deferred: Vec::new(),
            index: None,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_communication_slot_new.rs"]
mod tests;
