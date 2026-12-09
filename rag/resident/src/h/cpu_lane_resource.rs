use crate::a::batch_limit::BatchLimit;
use crate::a::pull_filter::PullFilter;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::d::queue::Queue;
use crate::f::batch_runner::BatchRunner;
use crate::g::lane_pool::LanePool;
use std::option::Option;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use crate::d::background_pool::BackgroundPool;
use std::sync::Weak;
/// Lane resource of the CPU. Every executing worker gets a lane of its own, so no worker waits
/// for a lane; the number of lanes follows the number of workers executing at once.
pub(crate) struct CpuLaneResource<M, P> {
    pub(crate) own: Arc<Queue<M, P, (), ()>>,
    pub(crate) shared: Option<Arc<Queue<M, P, (), ()>>>,
    pub(crate) filter: PullFilter<M>,
    pub(crate) limit: BatchLimit,
    pub(crate) notifier: SubengineNotifier,
    pub(crate) runner: Arc<dyn BatchRunner<P>>,
    pub(crate) lanes: LanePool,
    pub(crate) executor: Option<Weak<BackgroundPool>>,
    pub(crate) in_flight: AtomicUsize,
    /// Shared by all CPU lane resources of the sub-engine.
    pub(crate) active_workers: Arc<AtomicUsize>,
}
