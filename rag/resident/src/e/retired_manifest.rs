use crate::d::event::Event;
use crate::b::region_handle::RegionHandle;
use std::vec::Vec;

pub(crate) struct RetiredManifest {
    pub(crate) region: RegionHandle,
    pub(crate) markers: Vec<Event>,
}
