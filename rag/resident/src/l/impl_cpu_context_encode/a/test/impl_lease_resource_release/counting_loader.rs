use parking_lot::Mutex;
use std::option::Option;
use std::string::String;
use std::sync::atomic::AtomicUsize;

pub(crate) struct CountingLoader {
    pub(crate) calls: AtomicUsize,
    pub(crate) fail: Mutex<Option<String>>,
    pub(crate) panic: bool,
}
