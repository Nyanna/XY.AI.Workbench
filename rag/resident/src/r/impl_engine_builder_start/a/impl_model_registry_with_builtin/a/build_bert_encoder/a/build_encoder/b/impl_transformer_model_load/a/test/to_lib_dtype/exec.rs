use crate::e::batch_spec::BatchSpec;
use crate::a::launch_outcome::LaunchOutcome;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct Exec {
    pub(crate) outcome: Result<LaunchOutcome, String>,
    pub(crate) specs: Arc<Mutex<Vec<BatchSpec>>>,
}
