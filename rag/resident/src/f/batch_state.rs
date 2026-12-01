use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::c::range_cursor::RangeCursor;
use std::option::Option;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) struct BatchState {
    pub(crate) spec: Arc<BatchSpec>,
    pub(crate) mode: BatchMode,
    pub(crate) event: Option<Event>,
    pub(crate) signal: Option<EventSignal>,
    pub(crate) ranges: Vec<RangeCursor>,
    pub(crate) fresh_start: usize,
    pub(crate) queries_done: u32,
    pub(crate) reported: u64,
    pub(crate) running: bool,
    pub(crate) finished: bool,
}
