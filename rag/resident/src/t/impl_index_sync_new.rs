use crate::b::device_readback::DeviceReadback;
use crate::d::channel_fn::channel;
use crate::d::index::Index;
use crate::m::gpu_manager::GpuManager;
use crate::t::index_store::IndexStore;
use crate::t::index_sync::IndexSync;
use crate::t::pending_meta_index::PendingMetaIndex;
use std::clone::Clone;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl IndexSync {
    /// `capacity` bounds the announced writes between two passes.
    pub(crate) fn new(
        gpu: Arc<GpuManager>,
        store: Arc<IndexStore>,
        readback: Arc<dyn DeviceReadback>,
        capacity: usize,
    ) -> IndexSync {
        let (writes, _hits, consumer) = channel(capacity, 1);
        let metas = Arc::new(PendingMetaIndex { store, metas: Mutex::new(HashMap::new()) });
        let slot = gpu.communication_slot(consumer, readback, Arc::clone(&metas) as Arc<dyn Index>);
        IndexSync {
            gpu,
            metas,
            writes: Mutex::new(writes),
            slot: Mutex::new(slot),
            announced: Mutex::new(Vec::new()),
        }
    }
}
