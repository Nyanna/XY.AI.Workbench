#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::probe::Probe;
use std::sync::atomic::Ordering;

impl Probe {
    pub(crate) fn activations(&self) -> usize {
        self.activations.load(Ordering::SeqCst)
    }
}
