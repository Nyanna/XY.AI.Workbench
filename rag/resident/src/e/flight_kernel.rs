use crate::d::build_result::BuildResult;
use std::option::Option;
use std::sync::Condvar;
use std::sync::Mutex;

pub(crate) struct FlightKernel {
    pub(crate) result: Mutex<Option<BuildResult>>,
    pub(crate) ready: Condvar,
}
