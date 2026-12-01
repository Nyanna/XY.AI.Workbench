use crate::b::stamp_signal::StampSignal;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) struct CountingIndex {
    pub(crate) calls: AtomicUsize,
    pub(crate) signal: Arc<StampSignal>,
}
