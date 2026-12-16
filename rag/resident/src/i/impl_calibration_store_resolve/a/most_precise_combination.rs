use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::c::accumulator::accumulator;
use crate::c::fp16::fp16;
use crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute;
use crate::c::fp32_fn::fp32;
use crate::c::int8::int8;
use crate::c::int8_dp4a::int8_dp4a;
use crate::c::int8_vnni::int8_vnni;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

pub(crate) fn most_precise_combination(caps: &CapabilitySet) -> Combination {
    let mut map = BTreeMap::new();
    for axis in caps.axes() {
        let Some(set) = caps.values(axis) else {
            continue;
        };
        let ordered = ordered_values(set);
        let pick = if is_precision_axis(axis) {
            ordered
                .iter()
                .fold(
                    None,
                    |best: Option<&ValueCapability>, v| match best {
                        Some(b) if precision_rank(b) >= precision_rank(v) => Some(b),
                        _ => Some(v),
                    },
                )
        } else {
            ordered.first()
        };
        if let Some(v) = pick {
            map.insert(axis.clone(), v.clone());
        }
    }
    Combination::from_values(map).unwrap_or_default()
}

pub(crate) fn is_precision_axis(axis: &AxisCapability) -> bool {
    *axis == crate::c::operands::operands() || *axis == crate::c::accumulator::accumulator() || *axis == crate::c::scoring_fn::scoring()
}

/// Numeric values first (ascending), then the rest in byte order.
pub(crate) fn ordered_values(set: &BTreeSet<ValueCapability>) -> Vec<ValueCapability> {
    let mut out: Vec<ValueCapability> = set.iter().cloned().collect();
    out.sort_by_cached_key(|v| {
        let n = v.as_str().parse::<u64>().ok();
        (n.is_none(), n.unwrap_or(0), v.clone())
    });
    out
}

pub(crate) fn precision_rank(v: &ValueCapability) -> u8 {
    if *v == crate::c::fp32_fn::fp32() {
        4
    } else if *v == crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute() {
        3
    } else if *v == crate::c::fp16::fp16() {
        2
    } else if *v == crate::c::int8::int8() || *v == crate::c::int8_vnni::int8_vnni()
        || *v == crate::c::int8_dp4a::int8_dp4a()
    {
        1
    } else {
        0
    }
}

#[cfg(test)]
#[path = "test/most_precise_combination.rs"]
mod tests;
