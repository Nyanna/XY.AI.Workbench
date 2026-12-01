use crate::a::access_method::AccessMethod;
use crate::b::stamp_signal::StampSignal;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct FakeIndexScope {
    pub(crate) methods: Vec<AccessMethod>,
    pub(crate) entries: BTreeMap<u64, u64>,
    pub(crate) tree: BTreeMap<u64, Vec<u64>>,
    pub(crate) cells: BTreeMap<u64, Vec<u64>>,
    pub(crate) signal: Arc<StampSignal>,
    pub(crate) reads: Mutex<Vec<u64>>,
    pub(crate) touches: AtomicUsize,
}
