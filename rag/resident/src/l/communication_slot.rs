use crate::b::device_readback::DeviceReadback;
use crate::b::embedding_write::EmbeddingWrite;
use crate::d::index::Index;
use crate::k::mapping_source::MappingSource;
use crate::c::queue_consumer::QueueConsumer;
use crate::d::residency_directory::ResidencyDirectory;
use crate::g::segment_directory::SegmentDirectory;
use crate::e::update_applier::UpdateApplier;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

/// Single-owner completion state: deferred writes and the queue consumer.
pub(crate) struct CommunicationSlot {
    pub(crate) consumer: QueueConsumer,
    pub(crate) readback: Arc<dyn DeviceReadback>,
    pub(crate) dir: Arc<dyn SegmentDirectory>,
    pub(crate) mapping: Arc<dyn MappingSource>,
    pub(crate) updates: Arc<Mutex<dyn UpdateApplier>>,
    pub(crate) residency: Arc<Mutex<ResidencyDirectory>>,
    pub(crate) deferred: Vec<EmbeddingWrite>,
    pub(crate) index: Option<Arc<dyn Index>>,
}
