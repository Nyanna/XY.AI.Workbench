use std::sync::atomic::AtomicUsize;

pub(crate) struct StubSubengine {
    pub(crate) name: &'static str,
    pub(crate) starts: AtomicUsize,
}
