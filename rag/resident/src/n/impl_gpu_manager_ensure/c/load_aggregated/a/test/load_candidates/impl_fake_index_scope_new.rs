use crate::a::access_method::AccessMethod;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

impl FakeIndexScope {
    pub(crate) fn new(methods: &[AccessMethod]) -> Self {
        Self {
            methods: methods.to_vec(),
            entries: BTreeMap::new(),
            tree: BTreeMap::new(),
            cells: BTreeMap::new(),
            signal: StampSignal::new(Stamp(1)),
            reads: Mutex::new(Vec::new()),
            touches: AtomicUsize::new(0),
        }
    }
}
