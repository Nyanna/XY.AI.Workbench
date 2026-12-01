use crate::d::snapshot::Snapshot;
use std::default::Default;
use std::option::Option;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct MockSource {
    pub(crate) current: Mutex<Option<Snapshot>>,
    pub(crate) saved: Mutex<Vec<u64>>,
    pub(crate) taken: AtomicUsize,
    pub(crate) active: AtomicUsize,
    pub(crate) max_active: AtomicUsize,
    pub(crate) delay: Duration,
    pub(crate) panic_once: AtomicBool,
}
