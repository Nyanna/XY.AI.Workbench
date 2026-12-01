#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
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
