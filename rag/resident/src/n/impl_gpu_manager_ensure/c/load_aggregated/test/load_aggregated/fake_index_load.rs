use crate::b::stamp_signal::StampSignal;
use std::collections::BTreeMap;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct FakeIndexLoad {
    pub(crate) entries: BTreeMap<u64, u64>,
    pub(crate) signal: Arc<StampSignal>,
    pub(crate) reads: Mutex<Vec<u64>>,
    pub(crate) touches: AtomicUsize,
    pub(crate) rendezvous: Option<Arc<AtomicUsize>>,
    pub(crate) met: Mutex<bool>,
}
