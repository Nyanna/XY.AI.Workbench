use crate::f::allocator::Allocator;
use crate::a::min_alignment::MIN_ALIGNMENT;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::e::state_segment::StateSegment;
use crate::d::segment_arena_error::SegmentArenaError::InvalidConfig;
use std::borrow::Borrow;
use std::convert::From;
use std::default::Default;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Mutex;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn new(
        allocator: A,
        config: SegmentArenaConfig,
    ) -> Result<Self, SegmentArenaError> {
        if !config.alignment.is_power_of_two() || config.alignment < MIN_ALIGNMENT
            || config.reserve_bp > 10_000 || config.concurrent_replacements == 0
        {
            return Err(InvalidConfig);
        }
        let capacity = allocator.borrow().capacity();
        let reserve = ((u128::from(capacity) * u128::from(config.reserve_bp) + 9_999)
            / 10_000) as u64;
        Ok(SegmentArena {
            allocator,
            config,
            capacity,
            reserve,
            state: Mutex::new(StateSegment::default()),
        })
    }
}

#[cfg(test)]
#[path = "test/impl_segment_arena_new.rs"]
mod tests;
