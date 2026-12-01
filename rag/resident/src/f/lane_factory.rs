use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;

/// Creates lanes. For GPU devices the returned lane must have a stream.
pub(crate) trait LaneFactory: Send + Sync {
    fn create(&self, cfg: &LaneConfig) -> Result<Lane, String>;
}
