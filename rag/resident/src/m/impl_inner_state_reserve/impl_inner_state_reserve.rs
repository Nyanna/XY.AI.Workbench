use crate::c::target_placement::TargetPlacement::Published;
use crate::c::target_placement::TargetPlacement::Unpublished as TargetPlacementUnpublished;
use crate::d::write_error::WriteError::NoFreeSlot;
use crate::e::gpu_manager_error::GpuManagerError::SlotWrite;
use crate::h::reserve::Reserve::Got;
use crate::h::reserve::Reserve::NoRoom;
use crate::h::reserve::Reserve::Present;
use crate::a::centroid_id::CentroidId;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::b::region_handle::RegionHandle;
use crate::c::reservation::Reservation;
use crate::h::reserve::Reserve;
use crate::g::reserved_placement::ReservedPlacement;
use crate::c::segment::Segment;
use crate::a::segment_id::SegmentId;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::j::state_state::StateState;
use crate::g::unpublished::Unpublished;
use crate::a::lock::lock;
use std::boxed::Box;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl InnerState {
    pub(crate) fn reserve(
        &self,
        entry: EntryRef,
        tokens: u32,
        recheck: bool,
    ) -> Result<Reserve, GpuManagerError> {
        let mut state = lock(&self.state);
        if recheck && state.in_flight.contains(&entry.entry) {
            return Ok(Present);
        }
        let mut found: Option<ReservedPlacement> = None;
        for open in state.unpublished.iter().rev() {
            if open.writer.free_slots() == 0 {
                continue;
            }
            match open.writer.reserve(entry, tokens, None) {
                Ok(reservation) => {
                    found = Some(ReservedPlacement {
                        target: TargetPlacementUnpublished(open.segment.region),
                        writer: Arc::clone(&open.writer),
                        view: open.view,
                        reservation,
                        in_flight: true,
                    });
                    break;
                }
                Err(NoFreeSlot) => {}
                Err(e) => return Err(SlotWrite(e)),
            }
        }
        if found.is_none() {
            for record in state.records.iter().rev() {
                let Some(writer) = &record.writer else {
                    continue;
                };
                if writer.free_slots() == 0 {
                    continue;
                }
                match writer.reserve(entry, tokens, None) {
                    Ok(reservation) => {
                        found = Some(ReservedPlacement {
                            target: Published(record.id),
                            writer: Arc::clone(writer),
                            view: record.view,
                            reservation,
                            in_flight: false,
                        });
                        break;
                    }
                    Err(NoFreeSlot) => {}
                    Err(e) => return Err(SlotWrite(e)),
                }
            }
        }
        Ok(
            match found {
                Some(reserved) => {
                    if reserved.in_flight {
                        state.in_flight.insert(entry.entry);
                    }
                    Got(Box::new(reserved))
                }
                None => NoRoom,
            },
        )
    }
}
