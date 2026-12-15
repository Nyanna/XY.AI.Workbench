use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::Ordering;
use std::cmp::PartialOrd;
use std::iter::Iterator;
use std::ops::Fn;
use std::vec::Vec;
use std::cmp::Ordering::Equal;

pub(crate) fn pareto_front<T: Clone>(items: &[T], key: impl Fn(&T) -> (f64, f64)) -> Vec<T> {
    let mut keyed: Vec<(usize, f64, f64)> = items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| {
            let (t, d) = key(item);
            (t.is_finite() && d.is_finite()).then_some((i, t, d))
        })
        .collect();
    keyed.sort_by(|a, b| {
        a.1.partial_cmp(&b.1)
            .unwrap_or(Equal)
            .then(a.2.partial_cmp(&b.2).unwrap_or(Equal))
            .then(a.0.cmp(&b.0))
    });
    let mut best = f64::INFINITY;
    let mut out = Vec::new();
    for (i, _, d) in keyed {
        if d < best {
            best = d;
            out.push(items[i].clone());
        }
    }
    out
}

#[cfg(test)]
#[path = "test/pareto_front.rs"]
mod tests;
