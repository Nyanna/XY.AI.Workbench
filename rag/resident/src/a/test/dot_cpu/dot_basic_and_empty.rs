use crate::a::dot_cpu::dotCpu;
use std::iter::Iterator;
use std::ops::Mul;
use std::vec::Vec;

#[test]
fn dot_basic_and_empty() {
    assert_eq!(dotCpu(& [], & []), 0.0);
    let a: Vec<f32> = (1..=11).map(|x| x as f32).collect();
    let expected: f32 = a.iter().map(|x| x * x).sum();
    assert_eq!(dotCpu(& a, & a), expected);
}
