use crate::b::hint_plan::HintPlan;
use crate::a::span::Span;
use std::clone::Clone;
use std::cmp::Ord;
use std::collections::HashSet;
use std::convert::From;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;
use crate::b::hint_plan::HintPlan::Dense;
use crate::b::hint_plan::HintPlan::Scattered;

pub(crate) fn plan_hints(ranges: &[Option<Span>]) -> HintPlan {
    let mut distinct: Vec<Span> = Vec::new();
    let mut seen: HashSet<Span> = HashSet::new();
    for &(offset, len) in ranges.iter().flatten() {
        if len > 0 && seen.insert((offset, len)) {
            distinct.push((offset, len));
        }
    }
    if distinct.is_empty() {
        return HintPlan::None;
    }
    let start = distinct.iter().map(|r| r.0).min().unwrap_or(0);
    let end = distinct.iter().map(|r| r.0.saturating_add(r.1)).max().unwrap_or(start);
    let span_len = end - start;
    let mut sorted = distinct.clone();
    sorted.sort_unstable();
    let mut covered: u128 = 0;
    let mut run: Option<(u64, u64)> = None;
    for (offset, len) in sorted {
        let range_end = offset.saturating_add(len);
        run = match run {
            Some((run_start, run_end)) if offset <= run_end => {
                Some((run_start, run_end.max(range_end)))
            }
            Some((run_start, run_end)) => {
                covered += u128::from(run_end - run_start);
                Some((offset, range_end))
            }
            None => Some((offset, range_end)),
        };
    }
    if let Some((run_start, run_end)) = run {
        covered += u128::from(run_end - run_start);
    }
    if covered * 2 >= u128::from(span_len) {
        Dense((start, span_len))
    } else {
        Scattered(distinct)
    }
}

#[cfg(test)]
#[path = "test/plan_hints.rs"]
mod tests;
