use crate::a::batch_limit::BatchLimit;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::batch_runner::BatchRunner;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::lane_pool::LanePool;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use crate::d::queue::Queue;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::a::lane_set_error::LaneSetError::InvalidLimit;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

impl<M, P> CpuLaneResource<M, P> {
    /// Takes no lanes up front. Starts no threads.
    pub(crate) fn new(
        cfg: LaneResourceConfig<M, P>,
        lanes: LanePool,
        active_workers: Arc<AtomicUsize>,
        runner: Arc<dyn BatchRunner<P>>,
    ) -> Result<Arc<Self>, LaneSetError> {
        if !cfg.limit.is_valid() {
            return Err(InvalidLimit);
        }
        Ok(
            Arc::new(Self {
                own: cfg.own,
                shared: cfg.shared,
                filter: cfg.filter,
                limit: cfg.limit,
                notifier: cfg.notifier,
                runner,
                lanes,
                active_workers,
            }),
        )
    }
}
