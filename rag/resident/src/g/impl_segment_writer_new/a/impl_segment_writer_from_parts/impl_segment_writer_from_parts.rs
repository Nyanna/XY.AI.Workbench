use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::a::no_centroid::NO_CENTROID;
use crate::c::pending_slot::PendingSlot;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use crate::e::writer_state::WriterState;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::RwLock;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;
use crate::c::slot_error::SlotError::SlotOutOfRange;
use crate::c::slot_error::SlotError::ValueCountMismatch;
use crate::d::write_error::WriteError::Slot;
use std::sync::atomic::Ordering::Relaxed;

impl SegmentWriter {
    /// Slots below `used_slots` are never handed out; `next_write_no` (>= 1) is the next write number.
    pub(crate) fn from_parts(
        view: SegmentView,
        states: Arc<SlotStates>,
        assignment: Arc<SlotAssignment>,
        used_slots: u32,
        next_write_no: u64,
    ) -> Result<SegmentWriter, WriteError> {
        let count = view.slot_count();
        if used_slots > count {
            return Err(
                Slot(SlotOutOfRange {
                    slot: used_slots,
                    count,
                }),
            );
        }
        if states.slot_count() != count {
            return Err(
                Slot(SlotOutOfRange {
                    slot: states.slot_count(),
                    count,
                }),
            );
        }
        if assignment.slot_count() != count {
            return Err(
                Slot(SlotOutOfRange {
                    slot: assignment.slot_count(),
                    count,
                }),
            );
        }
        if next_write_no == 0 {
            return Err(
                Slot(ValueCountMismatch {
                    expected: 1,
                    got: 0,
                }),
            );
        }
        Ok(SegmentWriter {
            id: NEXT_WRITER_ID.fetch_add(1, Relaxed),
            view,
            state: Mutex::new(WriterState {
                cursor: used_slots,
                next_write_no,
                pending: HashMap::new(),
                queue: VecDeque::new(),
                last_sweep: Instant::now(),
                ttl: RESERVATION_TTL,
                sweep_interval: SWEEP_INTERVAL,
            }),
            states,
            assignment,
            replaced: RwLock::new(HashMap::new()),
            write_nos: (0..count).map(|_| AtomicU64::new(0)).collect(),
            centroids: (0..count).map(|_| AtomicU32::new(NO_CENTROID)).collect(),
        })
    }
}

pub(crate) static NEXT_WRITER_ID: AtomicU64 = AtomicU64::new(1);

pub(crate) const RESERVATION_TTL: Duration = Duration::from_secs(120);

pub(crate) const SWEEP_INTERVAL: Duration = Duration::from_secs(10);
