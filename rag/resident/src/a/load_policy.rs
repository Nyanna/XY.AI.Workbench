use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LoadPolicy {
    pub(crate) density_threshold: f64,
    pub(crate) segment_bytes: u64,
    pub(crate) direct_map_max_bytes: u64,
}
