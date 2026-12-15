use crate::a::d_type::DTypeD;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::l::inner_state::InnerState;
use crate::h::kernel_slot::KernelSlot;
use crate::h::reserve::Reserve;
use crate::g::reserved_placement::ReservedPlacement;
use crate::a::slot_class::SlotClass;
use crate::d::write_error::WriteError;
use crate::c::entry_ref_fn::entry_ref;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::ops::Deref;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::d::write_error::WriteError::NoFreeSlot;
use crate::e::gpu_manager_error::GpuManagerError::DTypeMismatch;
use crate::e::gpu_manager_error::GpuManagerError::InvalidConfig;
use crate::e::gpu_manager_error::GpuManagerError::SlotWrite;
use crate::h::reserve::Reserve::Got;
use crate::h::reserve::Reserve::NoRoom;
use crate::h::reserve::Reserve::Present;

impl GpuManager {
    /// Reserves one single-row slot per entry for a kernel write, in input order, and creates
    /// segments as needed. On failure nothing stays reserved.
    pub(crate) fn reserve_kernel_slots(
        &self,
        ids: &[EntryId],
    ) -> Result<Vec<KernelSlot>, GpuManagerError> {
        let inner = &*self.inner;
        let index = inner.index()?;
        if index.dtype() != inner.cfg.dtype {
            return Err(DTypeMismatch {
                index: index.dtype(),
                configured: inner.cfg.dtype,
            });
        }
        let max = inner.cfg.class.max_tokens();
        if max != 1 {
            return Err(InvalidConfig(format!(
                "kernel writes need single-row slots, the slot class holds {max} rows"
            )));
        }
        let _place = lock(&inner.place_lock);
        let mut slots = Vec::with_capacity(ids.len());
        for &id in ids {
            let entry = entry_ref(id);
            let mut reserved = inner.reserve(entry, 1, false);
            if matches!(reserved, Ok(Reserve::NoRoom)) {
                reserved = inner.create_segment().and_then(|()| inner.reserve(entry, 1, false));
            }
            let failure = match reserved {
                Ok(Got(placement)) => {
                    slots.push(KernelSlot { entry: id, placement: *placement });
                    continue;
                }
                Ok(Present | NoRoom) => {
                    SlotWrite(NoFreeSlot)
                }
                Err(e) => e,
            };
            self.abandon_kernel_slots(slots);
            return Err(failure);
        }
        Ok(slots)
    }
}
