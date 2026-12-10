use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::batch_runner::BatchRunner;
use crate::a::device_handle::DeviceHandle;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::g::gpu_lane_factory::GpuLaneFactory;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::p::gpu_subengine::GpuSubengine;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::lane_kind::LaneKind;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use crate::d::lane_config_fn::lane_config;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

impl GpuSubengine {
    /// Builds a lane resource with `worker_lanes` new Query lanes, each with its own stream.
    pub(crate) fn build_lane_resource<M, P>(
        &self,
        cfg: LaneResourceConfig<M, P>,
        runner: Arc<dyn BatchRunner<P>>,
    ) -> Result<Arc<GpuLaneResource<M, P>>, GpuError>
    where
        P: BatchPayload,
        M: BatchMeta + HasResourceRequirements + Send + Sync + 'static,
    {
        if cfg.device != self.device() {
            return Err(
                GpuError::InvalidConfig(
                    format!(
                        "lane resource device is {}, expected {}", cfg.device, self
                        .device()
                    ),
                ),
            );
        }
        if cfg.completion.is_none() {
            return Err(
                GpuError::InvalidConfig(
                    "a GPU lane resource needs a completion tracker".to_string(),
                ),
            );
        }
        let lane_cfg = lane_config(
            LaneKind::Query,
            self.device(),
            self.cfg.lane_workspace_bytes,
        );
        let lanes = (0..self.cfg.worker_lanes)
            .map(|_| self.lanes.create(&lane_cfg))
            .collect::<Result<Vec<Lane>, String>>()
            .map_err(GpuError::Backend)?;
        GpuLaneResource::new(cfg, lanes, runner).map_err(GpuError::LaneSet)
    }
}

#[cfg(test)]
#[path = "test/impl_gpu_subengine_build_lane_resource.rs"]
mod tests;
