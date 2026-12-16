use crate::a::lane_kind::LaneKind;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

pub(crate) struct TestFactory {
    pub(crate) calls: AtomicUsize,
    pub(crate) created: AtomicUsize,
    pub(crate) live_streams: Arc<AtomicUsize>,
    pub(crate) stream: AtomicBool,
    pub(crate) fail: Mutex<Option<LaneKind>>,
    pub(crate) delay_ms: AtomicUsize,
}
