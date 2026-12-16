use crate::d::bump_segment::BumpSegment;
use crate::c::segment::Segment;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::a::align_up_segment::align_upSegment;
use crate::d::segment_arena_error::SegmentArenaError::Exhausted;
use crate::d::segment_arena_error::SegmentArenaError::InvalidAlignment;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl BumpSegment {
    /// Returns the absolute arena address aligned to `align` (power of two >= 1).
    pub(crate) fn claim(&mut self, len: u64, align: u64) -> Result<u64, SegmentArenaError> {
        if !align.is_power_of_two() {
            return Err(InvalidAlignment);
        }
        let base = self.segment.offset;
        let placed = base
            .checked_add(self.cursor)
            .and_then(|p| align_upSegment(p, align))
            .and_then(|addr| addr.checked_add(len).map(|end| (addr, end)))
            .filter(|&(_, end)| {
                base.checked_add(self.segment.len).is_some_and(|limit| end <= limit)
            });
        match placed {
            Some((addr, end)) => {
                self.cursor = end - base;
                Ok(addr)
            }
            None => {
                Err(Exhausted {
                    requested: len,
                    available: self.remaining(),
                })
            }
        }
    }
}
