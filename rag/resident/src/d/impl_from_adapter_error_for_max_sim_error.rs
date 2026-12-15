use crate::a::adapter_error::AdapterError;
use crate::c::max_sim_error::MaxSimError;
use std::convert::From;
use std::string::ToString;
use crate::c::max_sim_error::MaxSimError::Launch;

impl From<AdapterError> for MaxSimError {
    fn from(e: AdapterError) -> Self {
        Launch(e.to_string())
    }
}
