use crate::a::arena_kind::ArenaKind;
use crate::a::arena_offset::ArenaOffset;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use log::warn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Bookkeeping {
    pub(crate) fn resolve(&self, region: &RegionHandle) -> Option<(ArenaOffset, u64)> {
        if self.is_live(region) {
            Some((region.offset(), region.len()))
        } else {
            warn!(
                "resolve of stale region arena={:?} offset={} len={} generation={}",
                region.arena(), region.offset(), region.len(), region.generation().0
            );
            None
        }
    }
}
