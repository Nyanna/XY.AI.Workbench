use std::sync::atomic::AtomicBool;

pub(crate) struct SwitchSink {
    pub(crate) fail: AtomicBool,
}
