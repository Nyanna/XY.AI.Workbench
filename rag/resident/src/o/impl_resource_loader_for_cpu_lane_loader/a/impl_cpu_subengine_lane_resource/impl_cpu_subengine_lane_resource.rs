use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::batch_runner::BatchRunner;
use crate::c::cpu_error::CpuError;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::device_handle::DeviceHandle;
use crate::g::gpu_completion::GpuCompletion;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::g::lane_pool::LanePool;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::Query;
use crate::c::cpu_error::CpuError::InvalidConfig;
use crate::c::cpu_error::CpuError::Lane;

impl CpuSubengine {
    /// Builds the lane resource. Lanes are created on demand and dropped after `ram_ttl` unused.
    pub(crate) fn lane_resource<M, P>(
        self: &Arc<Self>,
        cfg: LaneResourceConfig<M, P>,
        runner: Arc<dyn BatchRunner<P>>,
    ) -> Result<Arc<CpuLaneResource<M, P>>, CpuError>
    where
        P: BatchPayload,
        M: BatchMeta + HasResourceRequirements + Send + Sync + 'static,
    {
        if cfg.device != CpuHandle {
            return Err(
                InvalidConfig(
                    format!("lane resource device is {}, expected the CPU", cfg.device),
                ),
            );
        }
        if cfg.completion.is_some() {
            return Err(
                InvalidConfig(
                    "a cpu lane resource runs its batches synchronously and takes no completion tracker"
                        .to_string(),
                ),
            );
        }
        let lanes = LanePool::new(
            LaneConfig::preset(Query, CpuHandle),
            self.ram_ttl,
        );
        CpuLaneResource::new(cfg, lanes, Arc::clone(&self.active_workers), runner)
            .map_err(Lane)
    }
}
