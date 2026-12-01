use std::default::Default;
use std::sync::atomic::AtomicBool;

/// Per-subengine selector with a model-lock latch.
#[derive(Debug, Default)]
pub(crate) struct ProfileSelector {
    pub(crate) locked: AtomicBool,
}
