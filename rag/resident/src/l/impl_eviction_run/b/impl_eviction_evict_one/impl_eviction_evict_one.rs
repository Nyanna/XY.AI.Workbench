use crate::d::abort_cause::AbortCause;
use crate::g::address_map::AddressMap;
use crate::c::deferred_eviction::DeferredEviction;
use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::a::index_id::IndexId;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_table::SegmentTable;
use crate::e::state_eviction::StateEviction;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use log::info;
use log::warn;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::evict_reason::EvictReason::Idle;
use crate::d::abort_cause::AbortCause::Map;
use crate::d::abort_cause::AbortCause::Table;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction::Evicted;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction::Gone;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction::Skipped;

impl Eviction {
    pub(crate) fn evict_one(&self, key: EvictKey, tier: TierEviction, reason: EvictReason) -> StepEviction {
        let taken = {
            let mut st = lock(&self.state);
            if st.entries.get(&key).is_some_and(|t| t.eligible(tier)) {
                st.entries.remove(&key)
            } else {
                None
            }
        };
        let Some(tracked) = taken else {
            return Gone;
        };
        let spec = tracked.spec;
        let mut table = self.swap.next_table();
        let mut map = match self.store.next() {
            Ok(map) => map,
            Err(e) => return self.restore(key, tracked, Map(e)),
        };
        let in_table = table.remove(&spec.region);
        let in_map = map.remove(spec.segment);
        if !in_table && !in_map {
            warn!(
                "eviction index={} victim={} segment={} skipped: region unknown", self
                .index, key.0, spec.segment.0
            );
            return Skipped;
        }
        let epoch = if in_table {
            match self.swap.publish(table) {
                Ok(epoch) => epoch,
                Err(e) => return self.restore(key, tracked, Table(e)),
            }
        } else {
            self.swap.published_epoch()
        };
        if in_map {
            self.publish_map(map, spec.segment);
        }
        {
            let mut st = lock(&self.state);
            st.deferred
                .push(DeferredEviction {
                    region: spec.region,
                    epoch,
                    bytes: spec.size,
                    tier,
                });
            if reason != Idle {
                let floor = &mut st.floors[tier.index()];
                *floor = floor.max(tracked.priority);
            }
        }
        let decision = EvictionDecision {
            index: self.index.clone(),
            victim: key,
            segment: spec.segment,
            size: spec.size.max(1),
            bytes: spec.size,
            hits: tracked.hits,
            reason,
        };
        info!(
            "eviction index={} victim={} segment={} size={} bytes={} hits={} reason={}",
            decision.index, key.0, decision.segment.0, decision.size, decision.bytes,
            decision.hits, reason
        );
        Evicted(decision)
    }
}
