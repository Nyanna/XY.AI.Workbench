use crate::a::launch_outcome::LaunchOutcome;
use std::collections::VecDeque;
use std::result::Result;
use std::string::String;
use std::sync::Mutex;
use std::time::Duration;
use std::vec::Vec;

pub(crate) struct ScriptKernel {
    pub(crate) outcomes: Mutex<VecDeque<Result<LaunchOutcome, String>>>,
    pub(crate) calls: Mutex<Vec<(u32, Vec<u64>, Duration)>>,
    pub(crate) write: u64,
}
