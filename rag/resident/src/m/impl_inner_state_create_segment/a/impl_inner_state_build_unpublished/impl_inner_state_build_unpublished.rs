use crate::a::addr::Addr;
use crate::a::arena_kind::ArenaKind;
use crate::a::d_type::DTypeD;
use crate::a::generation::Generation;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::c::loaded_binding::LoadedBinding;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_states::SlotStates;
use crate::j::state_state::StateState;
use crate::g::unpublished::Unpublished;
use crate::d::write_error::WriteError;
use crate::a::lock::lock;
use std::convert::From;
use std::convert::Into;
use std::convert::TryFrom;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::e::gpu_manager_error::GpuManagerError::InvalidConfig;
use crate::e::gpu_manager_error::GpuManagerError::Memory;
use crate::e::gpu_manager_error::GpuManagerError::SegmentLimit;
use crate::e::gpu_manager_error::GpuManagerError::Slot;
use crate::e::gpu_manager_error::GpuManagerError::SlotWrite;

impl InnerState {
    pub(crate) fn build_unpublished(
        &self,
        segment: Segment,
    ) -> Result<Unpublished, GpuManagerError> {
        let handle = RegionHandle::new(
                IndexSegments,
                segment.offset,
                segment.len,
                segment.region.generation(),
            )
            .map_err(|e| Memory(e.to_string()))?;
        let device_base = self
            .services
            .device_base(&handle)
            .ok_or_else(|| Memory(
                "segment has no device address".into(),
            ))?;
        let slot_count = segment.len / self.slot_bytes;
        if slot_count == 0 {
            return Err(
                InvalidConfig("segment is shorter than one slot".into()),
            );
        }
        let slot_count = u32::try_from(slot_count)
            .map_err(|_| SegmentLimit)?;
        let first_slot = lock(&self.state).next_first_slot;
        let end = first_slot + u64::from(slot_count);
        let first = u32::try_from(first_slot)
            .map_err(|_| SegmentLimit)?;
        if end > u64::from(u32::MAX) {
            return Err(SegmentLimit);
        }
        let view = SegmentView::new(
                handle,
                slot_count,
                self.cfg.class,
                self.cfg.dim,
                self.cfg.dtype,
                handle.generation(),
            )
            .map_err(Slot)?;
        let writer = Arc::new(
            SegmentWriter::new(view, device_base).map_err(SlotWrite)?,
        );
        lock(&self.state).next_first_slot = end;
        Ok(Unpublished {
            segment,
            view,
            device_base,
            states: writer.states(),
            assignment: writer.assignment(),
            writer,
            first_slot: first,
            bindings: Vec::new(),
        })
    }
}
