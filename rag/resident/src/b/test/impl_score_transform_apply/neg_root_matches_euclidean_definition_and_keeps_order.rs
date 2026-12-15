use crate::a::score_transform::ScoreTransform;
use crate::b::impl_score_transform_apply::tests::neg_l2sq::neg_l2sq;
use std::cmp::PartialOrd;
use std::iter::Iterator;
use std::ops::Add;
use std::ops::Fn;
use std::ops::Sub;
use std::vec::Vec;
use crate::a::score_transform::ScoreTransform::NegRoot;

#[test]
fn neg_root_matches_euclidean_definition_and_keeps_order() {
    let q = [1.0f32, 2.0, 3.0];
    let rows = [[1.0f32, 2.0, 3.0], [0.0, 2.0, 5.0], [4.0, 4.0, 4.0], [-1.0, 0.0, 1.0]];
    let raw: Vec<f32> = rows.iter().map(|r| neg_l2sq(&q, r)).collect();
    let mapped: Vec<f32> = raw.iter().map(|s| NegRoot.apply(*s)).collect();
    for (r, m) in rows.iter().zip(&mapped) {
        let dist: f32 = q.iter().zip(r).map(|(a, b)| (a - b) * (a - b)).sum::<f32>().sqrt();
        assert!((m + dist).abs() < 1e-6);
    }
    let order = |v: &[f32]| {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|a, b| v[*b].partial_cmp(&v[*a]).unwrap());
        idx
    };
    assert_eq!(order(&raw), order(&mapped));
}
