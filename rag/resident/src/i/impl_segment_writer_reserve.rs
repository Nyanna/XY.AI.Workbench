use crate::d::write_error::WriteError::InvalidCentroid;
use crate::d::write_error::WriteError::NoFreeSlot;
use crate::d::write_error::WriteError::TokensExceedClass;
use crate::d::write_error::WriteError::TokensOutOfRange;
use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::a::max_tokens_segment::MAX_TOKENSSegment;
use crate::a::no_centroid::NO_CENTROID;
use crate::c::pending_slot::PendingSlot;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use crate::e::writer_state::WriterState;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Instant;

impl SegmentWriter {
    /// Reserves the next free slot; it stays invisible until committed.
    pub(crate) fn reserve(
        &self,
        entry: EntryRef,
        tokens: u32,
        centroid: Option<CentroidId>,
    ) -> Result<Reservation, WriteError> {
        if centroid == Some(CentroidId(NO_CENTROID)) {
            return Err(InvalidCentroid);
        }
        if tokens > MAX_TOKENSSegment {
            return Err(TokensOutOfRange {
                tokens,
            });
        }
        let max = self.view.class().max_tokens();
        if tokens > max {
            return Err(TokensExceedClass {
                tokens,
                max,
            });
        }
        let mut st = self.lock();
        Self::sweep_expired(&mut st, false);
        if st.cursor >= self.view.slot_count() {
            return Err(NoFreeSlot);
        }
        let slot = SlotKernel(st.cursor);
        let addr = self.assignment.device_addr(slot)?;
        let target = self.assignment.byte_range(slot)?;
        st.cursor += 1;
        st.pending
            .insert(
                slot.0,
                PendingSlot {
                    entry,
                    tokens,
                    centroid,
                    queued: false,
                    reserved_at: Instant::now(),
                },
            );
        Ok(Reservation {
            slot,
            entry,
            tokens,
            centroid,
            addr,
            target,
            writer_id: self.id,
        })
    }
}
