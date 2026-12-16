use crate::d::load_plan::LoadPlan::DirectMap;
use crate::d::load_plan::LoadPlan::Gather;
use crate::d::load_plan::LoadPlan::Segments;
use crate::g::impl_load_manager_plan::a::access::Access::Rare;
use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::a::geometry_load_strategy::GeometryLoadStrategy;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use log::debug;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::collections::BTreeMap;
use std::iter::Extend;
use std::iter::Iterator;
use std::vec::Vec;

/// Pure planning: the segment plan comes first, then the gather plan.
pub(crate) fn plan_loads(
    set: &EntrySet,
    access: Access,
    geometry: &dyn GeometryLoadStrategy,
    policy: &LoadPolicy,
) -> Vec<LoadPlan> {
    if set.is_empty() {
        return Vec::new();
    }
    if access == Rare {
        let total = set
            .iter()
            .fold(0u64, |acc, e| acc.saturating_add(geometry.entry_size(e)));
        if total <= policy.direct_map_max_bytes() {
            let plan = DirectMap {
                entries: set.clone(),
                bytes: total,
            };
            debug!("load plan: kind={} bytes={}", plan.kind(), total);
            return vec![plan];
        }
    }
    let mut groups: BTreeMap<u64, SegmentGroup> = BTreeMap::new();
    for entry in set.iter() {
        let group = groups
            .entry(geometry.segment_of(entry))
            .or_insert_with(|| SegmentGroup {
                requested: 0,
                entries: Vec::new(),
            });
        group.requested = group.requested.saturating_add(geometry.entry_size(entry));
        group.entries.push(entry);
    }
    let mut segments = Vec::new();
    let mut segment_bytes = 0u64;
    let mut gather = Vec::new();
    let mut gather_bytes = 0u64;
    for (segment, group) in groups {
        let size = geometry.segment_size(segment);
        let whole = size > 0
            && group.requested as f64 >= policy.density_threshold() * size as f64;
        debug!(
            "segment decision: segment={} requested={} size={} whole={}", segment, group
            .requested, size, whole
        );
        if whole {
            segments.push(segment);
            segment_bytes = segment_bytes.saturating_add(size);
        } else {
            gather_bytes = gather_bytes.saturating_add(group.requested);
            gather.extend(group.entries);
        }
    }
    gather.sort_unstable();
    let mut plans = Vec::with_capacity(2);
    if !segments.is_empty() {
        plans
            .push(Segments {
                segments,
                bytes: segment_bytes,
            });
    }
    if !gather.is_empty() {
        plans
            .push(Gather {
                entries: gather,
                bytes: gather_bytes,
            });
    }
    for plan in &plans {
        debug!("load plan: kind={} bytes={}", plan.kind(), plan.bytes());
    }
    plans
}

pub(crate) struct SegmentGroup {
    pub(crate) requested: u64,
    pub(crate) entries: Vec<u64>,
}

#[cfg(test)]
#[path = "test/plan_loads.rs"]
mod tests;
