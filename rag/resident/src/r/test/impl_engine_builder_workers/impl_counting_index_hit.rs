#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::counting_index::CountingIndex;
use std::sync::atomic::Ordering;

impl CountingIndex {
    pub(crate) fn hit(&self) {
        self.calls.fetch_add(1, Ordering::SeqCst);
    }
}
