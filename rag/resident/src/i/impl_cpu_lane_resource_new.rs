use crate::a::lane_set_error::LaneSetError;
use crate::f::batch_runner::BatchRunner;
use crate::g::lane_pool::LanePool;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::h::lane_resource_config::LaneResourceConfig;
use std::result::Result;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::option::Option::None;
impl<M, P> CpuLaneResource<M, P> {
    /// Takes no lanes up front. Starts no threads.
    pub(crate) fn new(
        cfg: LaneResourceConfig<M, P>,
        lanes: LanePool,
        active_workers: Arc<AtomicUsize>,
        runner: Arc<dyn BatchRunner<P>>,
    ) -> Result<Arc<Self>, LaneSetError> {
        if !cfg.limit.is_valid() {
            return Err(LaneSetError::InvalidLimit);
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
                executor: None,
                in_flight: AtomicUsize::new(0),
                active_workers,
            }),
        )
    }
}
