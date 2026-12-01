#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use parking_lot::Mutex;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

impl CountingLoader {
    pub(crate) fn failing(message: &str) -> Arc<Self> {
        Arc::new(Self {
            calls: AtomicUsize::new(0),
            fail: Mutex::new(Some(message.to_string())),
            panic: false,
        })
    }
}
