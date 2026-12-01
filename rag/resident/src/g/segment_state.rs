use crate::e::markers::Markers;
use crate::b::region_handle::RegionHandle;
use crate::f::retire_queue::RetireQueue;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct SegmentState {
    pub(crate) region: RegionHandle,
    pub(crate) markers: Mutex<Markers>,
    pub(crate) retire: Arc<RetireQueue>,
}
