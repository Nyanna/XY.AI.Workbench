use crate::d::index::Index;
use std::option::Option;
use std::sync::Arc;
use std::sync::Barrier;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

/// Reference implementation of the contract: the activation runs without any lock held.
pub(crate) struct TestLazy {
    pub(crate) slot: Mutex<Option<Arc<dyn Index>>>,
    pub(crate) attempts: AtomicUsize,
    pub(crate) failures_left: AtomicUsize,
    pub(crate) gate: Option<Barrier>,
}
