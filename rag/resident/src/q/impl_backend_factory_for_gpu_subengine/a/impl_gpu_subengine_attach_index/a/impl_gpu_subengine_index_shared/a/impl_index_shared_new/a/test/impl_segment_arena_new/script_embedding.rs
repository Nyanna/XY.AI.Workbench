use crate::a::launch_outcome::LaunchOutcome;
use crate::b::region_handle::RegionHandle;
use std::collections::VecDeque;
use std::default::Default;
use std::result::Result;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct ScriptEmbedding {
    pub(crate) outcomes: Mutex<VecDeque<Result<LaunchOutcome, String>>>,
    pub(crate) inputs: Mutex<Vec<RegionHandle>>,
}
