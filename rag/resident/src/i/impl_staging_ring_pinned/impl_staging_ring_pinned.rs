use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::f::inner_staging::InnerStaging;
use crate::b::payload_staging::PayloadStaging;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Condvar;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::slot_state::SlotState::Free;
use crate::b::payload_staging::PayloadStaging::Pinned;
use crate::d::staging_error::StagingError::Backend;
use crate::d::staging_error::StagingError::InvalidConfig;

impl StagingRing {
    /// Slots backed by pinned host memory, so uploads from a slot stay asynchronous.
    pub(crate) fn pinned(
        backend: &GpuBackendGpu,
        slot_count: usize,
        slot_size: usize,
    ) -> Result<StagingRing, StagingError> {
        if slot_count == 0 {
            return Err(InvalidConfig);
        }
        let mut slots = Vec::with_capacity(slot_count);
        for _ in 0..slot_count {
            let buffer = backend
                .allocate_pinned(slot_size)
                .map_err(Backend)?;
            slots
                .push(SlotStaging {
                    state: Free,
                    event: None,
                    seq: 0,
                    payload: Pinned(buffer),
                });
        }
        Ok(StagingRing {
            slot_size,
            inner: Mutex::new(InnerStaging {
                slots,
                last: slot_count - 1,
                next_seq: 0,
            }),
            changed: Condvar::new(),
        })
    }
}
