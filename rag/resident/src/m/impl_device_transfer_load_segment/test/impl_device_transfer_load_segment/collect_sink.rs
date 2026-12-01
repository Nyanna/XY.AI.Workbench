use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use std::default::Default;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct CollectSink {
    pub(crate) segments: Mutex<Vec<LoadedSegmentDeviceTransfer>>,
    pub(crate) fail: AtomicBool,
}
