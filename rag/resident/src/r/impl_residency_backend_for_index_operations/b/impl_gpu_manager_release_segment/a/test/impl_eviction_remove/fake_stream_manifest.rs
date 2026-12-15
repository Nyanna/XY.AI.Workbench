use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[derive(Debug)]
pub(crate) struct FakeStreamManifest {
    pub(crate) ready: Arc<AtomicBool>,
}
