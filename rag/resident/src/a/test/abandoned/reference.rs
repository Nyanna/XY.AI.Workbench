use std::cmp::Ord;
use std::cmp::PartialOrd;
use std::iter::Iterator;
use std::vec::Vec;

fn reference(k: usize, items: &[(u64, f32)]) -> Vec<(u64, f32)> {
    let mut v: Vec<(u64, f32)> = items.iter().copied().filter(|(_, s)| !s.is_nan()).collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    v.truncate(k);
    v
}
