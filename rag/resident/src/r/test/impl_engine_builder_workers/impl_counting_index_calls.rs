#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::counting_index::CountingIndex;
use std::sync::atomic::Ordering;

impl CountingIndex {
    pub(crate) fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}
