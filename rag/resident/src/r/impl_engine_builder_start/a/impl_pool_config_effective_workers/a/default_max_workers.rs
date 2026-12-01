use std::cmp::Ord;
use std::thread;

pub(crate) fn default_max_workers() -> usize {
    let cpus = thread::available_parallelism().map_or(1, |n| n.get());
    cpus.saturating_sub(1).max(1)
}
