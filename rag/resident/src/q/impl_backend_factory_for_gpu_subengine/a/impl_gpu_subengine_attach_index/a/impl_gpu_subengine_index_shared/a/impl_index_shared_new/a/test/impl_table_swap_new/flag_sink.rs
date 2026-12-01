use std::sync::atomic::AtomicBool;

pub(crate) struct FlagSink {
    pub(crate) fail: AtomicBool,
}
