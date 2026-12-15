use crate::d::event::Event;
use crate::f::inner_staging::InnerStaging;
use crate::b::payload_staging::PayloadStaging;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Condvar;
use std::sync::Mutex;
use crate::a::slot_state::SlotState::Free;
use crate::b::payload_staging::PayloadStaging::Heap;
use crate::d::staging_error::StagingError::InvalidConfig;

impl StagingRing {
    pub(crate) fn new(
        slot_count: usize,
        slot_size: usize,
    ) -> Result<StagingRing, StagingError> {
        if slot_count == 0 {
            return Err(InvalidConfig);
        }
        let slots = (0..slot_count)
            .map(|_| SlotStaging {
                state: Free,
                event: None,
                seq: 0,
                payload: Heap(vec![0u8; slot_size].into_boxed_slice()),
            })
            .collect();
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
