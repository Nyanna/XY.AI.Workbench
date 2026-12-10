#[cfg(test)]
use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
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
