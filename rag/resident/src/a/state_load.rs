use std::clone::Clone;
use std::marker::Copy;

#[derive(Clone, Copy, Debug)]
pub(crate) struct StateLoad {
    pub(crate) capacity: usize,
    pub(crate) throughput: f64,
    pub(crate) seeded: bool,
}
