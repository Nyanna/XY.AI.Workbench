use crate::d::bench_error::BenchError;
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::split_mix64::SplitMix64;
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::b::draw_unique_set::a::l2_normalize::l2_normalize;
use crate::d::bench_error::BenchError::CannotBuildUnique;
use std::collections::HashSet;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn draw_unique_set(
    rng: &mut SplitMix64,
    count: usize,
    dim: usize,
    what: &'static str,
) -> Result<Vec<Vec<f32>>, BenchError> {
    let mut accepted: Vec<Vec<f32>> = Vec::with_capacity(count);
    let mut seen: HashSet<Vec<u32>> = HashSet::with_capacity(count);
    let mut rejections = 0usize;
    while accepted.len() < count {
        let mut v: Vec<f32> = (0..dim).map(|_| rng.next_component()).collect();
        l2_normalize(&mut v);
        let zero = v.iter().all(|x| *x == 0.0);
        let bits: Vec<u32> = v.iter().map(|x| x.to_bits()).collect();
        if zero || seen.contains(&bits) {
            rejections += 1;
            if rejections >= MAX_CONSECUTIVE_REJECTIONS {
                return Err(CannotBuildUnique { what });
            }
            continue;
        }
        rejections = 0;
        seen.insert(bits);
        accepted.push(v);
    }
    Ok(accepted)
}

pub(crate) const MAX_CONSECUTIVE_REJECTIONS: usize = 1000;
