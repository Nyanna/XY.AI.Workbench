use crate::b::launch_args::LaunchArgs;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;

/// Implemented by the caller or the GPU binding; hands the work item to the lane unchanged.
pub(crate) trait LaunchLane<W>: Send + Sync {
    fn launch(&self, item: &W, args: &LaunchArgs) -> Result<(), String>;
}
