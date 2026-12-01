use crate::d::event::Event;
use crate::b::lane_config::LaneConfig;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::option::Option;
use std::sync::Mutex;
use std::vec::Vec;

/// Execution context owning its parameter block, workspace and stream.
pub(crate) struct Lane {
    pub(crate) cfg: LaneConfig,
    pub(crate) stream: Option<Box<dyn StreamBackend>>,
    pub(crate) params: Vec<u8>,
    pub(crate) workspace: Vec<u8>,
    pub(crate) last_event: Mutex<Option<Event>>,
}

#[cfg(test)]
#[path = "test/lane.rs"]
mod tests;
