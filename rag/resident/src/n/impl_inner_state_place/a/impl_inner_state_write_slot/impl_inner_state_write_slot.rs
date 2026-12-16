use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::b::region_handle::RegionHandle;
use crate::c::reservation::Reservation;
use crate::g::reserved_placement::ReservedPlacement;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::c::slot_error::SlotError;
use crate::d::write_error::WriteError;
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::decode_rows::decode_rows;
use crate::e::gpu_manager_error::GpuManagerError::Memory;
use crate::e::gpu_manager_error::GpuManagerError::Slot;
use crate::e::gpu_manager_error::GpuManagerError::SlotWrite;
use std::convert::Into;
use std::result::Result;
use std::string::ToString;

impl InnerState {
    pub(crate) fn write_slot(
        &self,
        reserved: &ReservedPlacement,
        vector: &[u8],
        tokens: u32,
    ) -> Result<(), GpuManagerError> {
        let values = decode_rows(self.cfg.dtype, vector);
        let bytes = reserved
            .view
            .encode_slot(tokens as usize, &values)
            .map_err(Slot)?;
        let handle = reserved.view.region();
        let offset = reserved
            .reservation
            .target
            .start
            .checked_sub(handle.offset())
            .ok_or_else(|| Memory(
                "slot lies before its segment".into(),
            ))?;
        let event = self
            .services
            .write_visible(&handle, offset, &bytes)
            .map_err(Memory)?;
        event.wait().map_err(|e| Memory(e.to_string()))?;
        reserved
            .writer
            .commit(&reserved.reservation, &event)
            .map_err(SlotWrite)
    }
}
