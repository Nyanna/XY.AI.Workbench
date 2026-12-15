use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use std::cmp::Ord;
use std::convert::From;
use crate::a::arena_kind::ArenaKind::IndexSegments;

impl ArenaCapacities {
    /// `index - index / max(generations, 1)`: the share of the index arena that
    /// is not the largest single generation.
    pub(crate) fn generation_reserve(&self, generations: u32) -> u64 {
        let idx = self.get(IndexSegments);
        idx - idx / u64::from(generations.max(1))
    }
}
