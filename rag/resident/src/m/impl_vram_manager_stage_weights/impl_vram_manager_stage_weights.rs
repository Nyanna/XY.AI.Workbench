use crate::c::access_region::AccessRegion;
use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::f::gpu_error::GpuError;
use crate::e::loaded_weights::LoadedWeights;
use crate::b::region_handle::RegionHandle;
use crate::h::reserved_vram::ReservedVram;
use crate::d::tensor_ref::TensorRef;
use crate::j::vram_manager::VramManager;
use crate::m::impl_vram_manager_stage_weights::a::weight_align::WEIGHT_ALIGN;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use crate::i::weight_set::WeightSet;
use crate::m::impl_vram_manager_stage_weights::b::align_up_vram::align_upVram;
use log::warn;
use std::clone::Clone;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;
use crate::b::allocator_error::AllocatorError::AllocationFailed;
use crate::c::weight_error::WeightError::CapacityExceeded;
use crate::f::gpu_error::GpuError::Backend;
use crate::f::gpu_error::GpuError::Memory;

impl VramManager {
    /// Copies the selected tensors of a mapped safetensors file into the Weights arena.
    pub(crate) fn stage_weights(
        &self,
        file: &WeightFile,
        select: &dyn Fn(&str) -> bool,
    ) -> Result<Arc<WeightSet>, GpuError> {
        let reserved = self.reserved()?;
        let overflow = || {
            GpuError::Weights(CapacityExceeded {
                required_end: u64::MAX,
                arena_capacity: reserved.weights.capacity,
                region_len: 0,
            })
        };
        let required = required_size(file, select).ok_or_else(overflow)?;
        if required == 0 {
            return Ok(
                Arc::new(WeightSet {
                    weights: LoadedWeights {
                        tensors: Vec::new(),
                        end_offset: 0,
                    },
                    extent: None,
                    bytes: 0,
                    owner: None,
                }),
            );
        }
        let reserve_len = align_upVram(required).ok_or_else(overflow)?;
        let allocator = reserved
            .allocators
            .shared(ArenaKind::Weights)
            .ok_or(Memory(AllocationFailed))?;
        let region = reserved
            .regions
            .get(&ArenaKind::Weights)
            .ok_or_else(|| Backend(
                "weights arena is not reserved".to_string(),
            ))?;
        let extent = allocator.allocate(reserve_len).map_err(Memory)?;
        let release = |extent: &RegionHandle| {
            if let Err(e) = allocator.free(extent) {
                warn!("weight extent at {} could not be freed: {e}", extent.offset());
            }
        };
        if extent.offset() % WEIGHT_ALIGN != 0 {
            release(&extent);
            return Err(Memory(AllocationFailed));
        }
        let loaded = match file
            .copy_to_arena(&reserved.weights, region, extent.offset(), select)
        {
            Ok(loaded) => loaded,
            Err(e) => {
                release(&extent);
                return Err(GpuError::Weights(e));
            }
        };
        Ok(
            Arc::new(WeightSet {
                weights: loaded,
                extent: Some(extent),
                bytes: reserve_len,
                owner: Some(Arc::clone(&reserved)),
            }),
        )
    }
}

/// End of the last selected tensor under the layout rule of `WeightFile::copy_to_arena`,
/// relative to an extent start that is aligned to `WEIGHT_ALIGN`.
pub(crate) fn required_size(file: &WeightFile, select: &dyn Fn(&str) -> bool) -> Option<u64> {
    let mut cursor = 0u64;
    for info in file.tensors() {
        if !select(&info.name) {
            continue;
        }
        let start = align_upVram(cursor)?;
        cursor = start.checked_add(info.data_end - info.data_begin)?;
    }
    Some(cursor)
}
