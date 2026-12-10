#[cfg(test)]
use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use parking_lot::Mutex;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

impl CountingLoader {
    pub(crate) fn panicking() -> Arc<Self> {
        Arc::new(Self {
            calls: AtomicUsize::new(0),
            fail: Mutex::new(None),
            panic: true,
        })
    }
}
