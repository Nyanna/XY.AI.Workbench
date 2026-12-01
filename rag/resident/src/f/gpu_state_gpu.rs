use crate::d::event::Event;
use crate::e::lane::Lane;
use crate::a::plan::Plan;
use std::collections::HashMap;
use std::option::Option;
use std::string::String;

pub(crate) struct GpuStateGpu {
    pub(crate) lane: Lane,
    pub(crate) plans: HashMap<(String, usize), Plan>,
    pub(crate) warmed: bool,
    /// Last event of work that was enqueued but not yet waited for.
    pub(crate) in_flight: Option<Event>,
}
