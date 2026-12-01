use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::batch_runner::BatchRunner;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::cpu_topology::CpuTopology;
use crate::a::device_handle::DeviceHandle;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::h::lane_resource::LaneResource;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result;
use std::sync::Arc;

impl CpuSubengine {
    /// Builds the lane resource with one stream-less lane per topology lane.
    pub(crate) fn lane_resource<M, P>(
        self: &Arc<Self>,
        cfg: LaneResourceConfig<M, P>,
        runner: Arc<dyn BatchRunner<P>>,
    ) -> Result<Arc<LaneResource<M, P>>, CpuError>
    where
        P: BatchPayload,
        M: BatchMeta + HasResourceRequirements + Send + Sync + 'static,
    {
        if cfg.device != DeviceHandle::Cpu {
            return Err(
                CpuError::InvalidConfig(
                    format!("lane resource device is {}, expected the CPU", cfg.device),
                ),
            );
        }
        let lanes = (0..self.topology.lane_count())
            .map(|_| Lane::new(
                LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu),
                None,
            ))
            .collect();
        LaneResource::new(cfg, lanes, runner).map_err(CpuError::Lane)
    }
}
