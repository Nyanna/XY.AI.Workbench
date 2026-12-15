use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;
use crate::e::loaded_weights::LoadedWeights;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::m::impl_vram_manager_stage_weights::a::weight_align::WEIGHT_ALIGN;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::ops::Fn;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::c::weight_error::WeightError::ArenaKindMismatch;
use crate::c::weight_error::WeightError::CapacityExceeded;

impl WeightFile {
    /// Copies all tensors selected by `select` into `region` starting at arena offset `base_offset`.
    pub(crate) fn copy_to_arena(
        &self,
        arena: &Arena,
        region: &AccessRegion,
        base_offset: u64,
        select: &dyn Fn(&str) -> bool,
    ) -> Result<LoadedWeights, WeightError> {
        if arena.kind != Weights {
            return Err(ArenaKindMismatch {
                got: arena.kind,
            });
        }
        let region_len = region.len() as u64;
        let exceeded = |required_end: u64| CapacityExceeded {
            required_end,
            arena_capacity: arena.capacity,
            region_len,
        };
        let mut plan: Vec<(&WeightInfo, u64)> = Vec::new();
        let mut cursor = base_offset;
        for info in &self.infos {
            if !select(&info.name) {
                continue;
            }
            let start = align_upWeight(cursor).ok_or_else(|| exceeded(u64::MAX))?;
            let end = start
                .checked_add(info.data_end - info.data_begin)
                .ok_or_else(|| exceeded(u64::MAX))?;
            plan.push((info, start));
            cursor = end;
        }
        if plan.is_empty() {
            return Ok(LoadedWeights {
                tensors: Vec::new(),
                end_offset: base_offset,
            });
        }
        if cursor > arena.capacity || cursor > region_len {
            return Err(exceeded(cursor));
        }
        let mut tensors = Vec::with_capacity(plan.len());
        for (info, start) in plan {
            let offset = usize::try_from(start).map_err(|_| exceeded(cursor))?;
            region.write(offset, self.bytes_of(info))?;
            let layout = LayoutLayout::contiguous(&info.shape, info.dtype);
            let t = TensorRef::with_offset(region.clone(), layout, offset)?;
            tensors.push((info.name.clone(), t));
        }
        Ok(LoadedWeights {
            tensors,
            end_offset: cursor,
        })
    }
}

pub(crate) fn align_upWeight(v: u64) -> Option<u64> {
    v.checked_add(WEIGHT_ALIGN - 1).map(|x| x & !(WEIGHT_ALIGN - 1))
}

#[cfg(test)]
#[path = "test/impl_weight_file_copy_to_arena.rs"]
mod tests;
