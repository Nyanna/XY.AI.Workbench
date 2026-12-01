use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::g::gpu_lane_factory::GpuLaneFactory;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::priority::Priority;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl LaneFactory for GpuLaneFactory {
    fn create(&self, cfg: &LaneConfig) -> Result<Lane, String> {
        let stream = self.backend.create_stream(self.ordinal, cfg.priority)?;
        Ok(Lane::new(cfg.clone(), Some(stream)))
    }
}
