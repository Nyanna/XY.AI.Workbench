use crate::c::entry_set::EntrySet;
use crate::a::geometry_load_strategy::GeometryLoadStrategy;
use crate::d::load_plan::LoadPlan;
use crate::d::load_plan::LoadPlan::DirectMap;
use crate::d::load_plan::LoadPlan::Gather;
use crate::d::load_plan::LoadPlan::Segments;
use std::collections::HashSet;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

pub(crate) fn prune_resident(
    plan: LoadPlan,
    resident: &HashSet<u64>,
    geometry: &dyn GeometryLoadStrategy,
) -> Option<LoadPlan> {
    let keep_entry = |e: &u64| !resident.contains(&geometry.segment_of(*e));
    let entry_bytes = |entries: &[u64]| {
        entries.iter().fold(0u64, |acc, e| acc.saturating_add(geometry.entry_size(*e)))
    };
    match plan {
        Segments { segments, .. } => {
            let kept: Vec<u64> = segments
                .into_iter()
                .filter(|s| !resident.contains(s))
                .collect();
            if kept.is_empty() {
                return None;
            }
            let bytes = kept
                .iter()
                .fold(0u64, |acc, s| acc.saturating_add(geometry.segment_size(*s)));
            Some(Segments {
                segments: kept,
                bytes,
            })
        }
        Gather { entries, .. } => {
            let kept: Vec<u64> = entries.into_iter().filter(keep_entry).collect();
            if kept.is_empty() {
                return None;
            }
            let bytes = entry_bytes(&kept);
            Some(Gather {
                entries: kept,
                bytes,
            })
        }
        DirectMap { entries, bytes } => {
            let kept: Vec<u64> = entries.iter().filter(keep_entry).collect();
            if kept.is_empty() {
                None
            } else if kept.len() as u128 == entries.len() {
                Some(DirectMap {
                    entries,
                    bytes,
                })
            } else {
                let bytes = entry_bytes(&kept);
                Some(DirectMap {
                    entries: EntrySet::from_ids(kept),
                    bytes,
                })
            }
        }
    }
}
