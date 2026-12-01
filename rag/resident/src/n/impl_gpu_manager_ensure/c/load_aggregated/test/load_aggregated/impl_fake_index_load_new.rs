#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::iter::Iterator;
use std::option::Option::None;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

impl FakeIndexLoad {
    pub(crate) fn new(ids: &[u64]) -> Self {
        Self {
            entries: ids.iter().map(|&i| (i, i + 100)).collect(),
            signal: StampSignal::new(Stamp(1)),
            reads: Mutex::new(Vec::new()),
            touches: AtomicUsize::new(0),
            rendezvous: None,
            met: Mutex::new(false),
        }
    }
}
