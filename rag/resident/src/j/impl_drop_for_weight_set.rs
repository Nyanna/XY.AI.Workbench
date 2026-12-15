use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::b::region_handle::RegionHandle;
use crate::h::reserved_vram::ReservedVram;
use crate::i::weight_set::WeightSet;
use log::warn;
use std::ops::Drop;
use std::option::Option::Some;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Weights;

impl Drop for WeightSet {
    fn drop(&mut self) {
        let (Some(extent), Some(owner)) = (self.extent.take(), self.owner.take()) else {
            return;
        };
        let Some(allocator) = owner.allocators.shared(Weights) else {
            return;
        };
        if let Err(e) = allocator.free(&extent) {
            warn!("weight extent at {} could not be freed: {e}", extent.offset());
        }
    }
}
