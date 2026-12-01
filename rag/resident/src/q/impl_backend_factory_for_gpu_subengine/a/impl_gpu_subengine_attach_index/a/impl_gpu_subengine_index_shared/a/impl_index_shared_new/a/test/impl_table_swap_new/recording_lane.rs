use crate::d::event::Event;
use crate::b::launch_args::LaunchArgs;
use std::default::Default;
use std::option::Option;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct RecordingLane {
    pub(crate) calls: Mutex<Vec<(usize, LaunchArgs)>>,
    pub(crate) fail: Option<String>,
    pub(crate) event: Option<Event>,
}
