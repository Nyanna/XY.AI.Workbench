use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[derive(Debug)]
pub(crate) struct FakeEventManifest {
    pub(crate) ready: Arc<AtomicBool>,
}
