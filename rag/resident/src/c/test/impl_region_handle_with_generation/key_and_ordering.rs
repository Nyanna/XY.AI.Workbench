use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use std::cmp::PartialOrd;
use std::collections::HashMap;
use std::ops::Index;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn key_and_ordering() {
    let g = Generation(0);
    let a = RegionHandle::new(Weights, 5, 5, g).unwrap();
    let b = a.with_generation(Generation(1));
    let mut m = HashMap::new();
    m.insert(a, 1);
    m.insert(b, 2);
    assert_eq!(m.len(), 2);
    assert_eq!(m[&a], 1);
    let c = RegionHandle::new(IndexSegments, 0, 0, g).unwrap();
    assert!(a < c);
    assert!(a < b);
    let d = RegionHandle::new(Weights, 5, 6, g).unwrap();
    assert!(b < d);
}
