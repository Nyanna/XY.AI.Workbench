use crate::c::placement::Placement::AlreadyPresent;
use crate::c::placement::Placement::Placed as PlacementPlaced;
use crate::c::target_placement::TargetPlacement::Published;
use crate::c::target_placement::TargetPlacement::Unpublished as TargetPlacementUnpublished;
use crate::d::write_error::WriteError::NoFreeSlot;
use crate::e::gpu_manager_error::GpuManagerError::SlotWrite;
use crate::h::reserve::Reserve::Got;
use crate::h::reserve::Reserve::NoRoom;
use crate::h::reserve::Reserve::Present;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::c::loaded_binding::LoadedBinding;
use crate::b::placed::Placed;
use crate::c::placement::Placement;
use crate::b::region_handle::RegionHandle;
use crate::c::reservation::Reservation;
use crate::g::reserved_placement::ReservedPlacement;
use crate::c::segment::Segment;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::j::state_state::StateState;
use crate::g::unpublished::Unpublished;
use crate::d::update_queue::UpdateQueue;
use crate::c::entry_ref_fn::entry_ref;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl InnerState {
    /// Places the entry in a new slot. The caller holds the placement lock.
    ///
    /// With `recheck` an entry that is in flight or waiting for its bind counts as present.
    pub(crate) fn place(
        &self,
        id: EntryId,
        vector: &[u8],
        tokens: u32,
        stamp: Stamp,
        recheck: bool,
    ) -> Result<Placement, GpuManagerError> {
        let entry = entry_ref(id);
        if recheck && self.is_waiting(id) {
            return Ok(AlreadyPresent);
        }
        let reserved = match self.reserve(entry, tokens, recheck)? {
            Present => return Ok(AlreadyPresent),
            Got(reserved) => reserved,
            NoRoom => {
                self.create_segment()?;
                match self.reserve(entry, tokens, recheck)? {
                    Got(reserved) => reserved,
                    Present => return Ok(AlreadyPresent),
                    NoRoom => {
                        return Err(SlotWrite(NoFreeSlot));
                    }
                }
            }
        };
        if let Err(e) = self.write_slot(&reserved, vector, tokens) {
            if reserved.in_flight {
                lock(&self.state).in_flight.remove(&id);
            }
            return Err(e);
        }
        let slot = reserved.reservation.slot;
        let segment = match reserved.target {
            Published(segment) => {
                self.services
                    .updates()
                    .push_bind(entry, SlotRef { segment, slot }, stamp);
                Some(segment)
            }
            TargetPlacementUnpublished(region) => {
                let mut state = lock(&self.state);
                if let Some(open) = state
                    .unpublished
                    .iter_mut()
                    .find(|u| u.segment.region == region)
                {
                    open.bindings
                        .push(LoadedBinding {
                            entry,
                            slot,
                            stamp,
                        });
                }
                None
            }
        };
        Ok(
            PlacementPlaced(Placed {
                bytes: self.slot_bytes,
                segment,
            }),
        )
    }
}
