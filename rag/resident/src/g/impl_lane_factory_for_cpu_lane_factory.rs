use crate::a::cpu_lane_factory::CpuLaneFactory;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use std::clone::Clone;
use std::option::Option::None;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl LaneFactory for CpuLaneFactory {
    fn create(&self, cfg: &LaneConfig) -> Result<Lane, String> {
        Ok(Lane::new(cfg.clone(), None))
    }
}
