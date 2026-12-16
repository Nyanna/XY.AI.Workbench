use std::sync::atomic::AtomicUsize;

pub(crate) struct MockBackendEmbedding {
    pub(crate) calls: AtomicUsize,
    pub(crate) fail: bool,
    pub(crate) wrong_count: bool,
}
