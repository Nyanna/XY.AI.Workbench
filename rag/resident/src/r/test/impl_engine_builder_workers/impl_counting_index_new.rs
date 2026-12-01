#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::counting_index::CountingIndex;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

impl CountingIndex {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            calls: AtomicUsize::new(0),
            signal: StampSignal::new(Stamp(0)),
        })
    }
}
