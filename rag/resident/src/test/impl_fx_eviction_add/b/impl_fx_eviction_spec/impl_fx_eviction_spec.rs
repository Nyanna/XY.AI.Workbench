use crate::g::address_map::AddressMap;
use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::f::entry_address::EntryAddress;

use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;

use crate::tests::impl_fx_eviction_add::b::impl_fx_eviction_spec::a::seg_len::SEG_LEN;
use crate::a::segment_id::SegmentId;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;

use crate::tests::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::entry_at_eviction::entry_atEviction;
use crate::a::arena_kind::ArenaKind::IndexSegments;

impl FxEviction {
    pub(crate) fn spec(&self, id: u64, tier: TierEviction, size: u64, cost: f64) -> TrackSpec {
        let region = self
            .allocators
            .allocator(IndexSegments)
            .unwrap()
            .allocate(SEG_LEN)
            .unwrap();
        let mut table = self.swap.next_table();
        table.add(region);
        self.swap.publish(table).unwrap();
        let mut map = self.store.next().unwrap();
        map.add(entry_atEviction(id)).unwrap();
        self.store.publish(map).unwrap();
        TrackSpec {
            tier,
            segment: SegmentId(id),
            region,
            size,
            reload_cost: cost,
            summary: false,
        }
    }
}
