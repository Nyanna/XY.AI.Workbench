#[cfg(test)]
use crate::e::lazy_index::tests::test_lazy::TestLazy;
use std::option::Option::None;
use std::option::Option;
use std::sync::Barrier;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

impl TestLazy {
    pub(crate) fn new(failures: usize, gate: Option<Barrier>) -> Self {
        TestLazy {
            slot: Mutex::new(None),
            attempts: AtomicUsize::new(0),
            failures_left: AtomicUsize::new(failures),
            gate,
        }
    }
}
