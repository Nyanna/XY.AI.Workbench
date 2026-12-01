use crate::c::launch_key::LaunchKey;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

pub(crate) trait WarmUp: Send + Sync {
    fn warm_up(&self, _key: &LaunchKey) -> Result<(), String> {
        Ok(())
    }
}
