use std::sync::atomic::Ordering::SeqCst;
use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;

impl CountingLoader {
    pub(crate) fn calls(&self) -> usize {
        self.calls.load(SeqCst)
    }
}
