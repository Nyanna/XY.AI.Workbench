use crate::b::cpu_compute_error::CpuComputeError;
use crate::c::max_sim::max_sim;
use crate::c::scan_slots::scan_slots;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn scan_matches_max_sim() {
    let q1: &[f32] = &[1.0, 0.0, 0.0, 1.0];
    let q2: &[f32] = &[];
    let s0: &[f32] = &[1.0, 0.0, 0.5, 0.5];
    let s2: &[f32] = &[0.0, 2.0];
    let slots = [Some(s0), None, Some(s2)];
    let out = scan_slots(&[q1, q2], &slots, 0..3, 2).unwrap();
    assert_eq!(out.len(), 6);
    for (i, s) in [Some(s0), None, Some(s2)].iter().enumerate() {
        assert_eq!(out[i], max_sim(q1, s.unwrap_or(& []), 2).unwrap());
        assert_eq!(out[3 + i], 0.0);
    }
    let sub = scan_slots(&[q1], &slots, 1..3, 2).unwrap();
    assert_eq!(sub, vec![out[1], out[2]]);
}
