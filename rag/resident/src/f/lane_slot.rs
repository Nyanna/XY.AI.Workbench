use crate::e::lane::Lane;
use crate::b::load_meter::LoadMeter;
use std::option::Option;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

pub(crate) struct LaneSlot {
    /// `None` while the lane is running a batch or is in flight.
    pub(crate) lane: Mutex<Option<Lane>>,
    pub(crate) freed: Condvar,
    pub(crate) busy: AtomicBool,
    pub(crate) meter: LoadMeter,
}
