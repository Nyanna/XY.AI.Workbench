use crate::a::batch_limit::BatchLimit;
use crate::a::model_id::ModelId;
use crate::a::pull_filter::PullFilter;
use crate::a::resource_kind::ResourceKind;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::d::queue::Queue;
use crate::f::batch_runner::BatchRunner;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::op_meta::OpMeta;
use crate::p::gpu_subengine::GpuSubengine;
use crate::t::resident_engine_types::ResidentStep;
use std::option::Option;
use std::sync::Arc;
use std::vec::Vec;

/// Loader of the lane resource of one GPU resource key. Every load builds a fresh lane resource
/// with streams of its own, so the key loads again after an eviction.
pub(crate) struct GpuLaneLoader {
    pub(crate) sub: Arc<GpuSubengine>,
    pub(crate) runner: Arc<dyn BatchRunner<ResidentStep>>,
    pub(crate) own: Arc<Queue<OpMeta, ResidentStep, (), ()>>,
    pub(crate) shared: Option<Arc<Queue<OpMeta, ResidentStep, (), ()>>>,
    pub(crate) filter: PullFilter<OpMeta>,
    pub(crate) completion: Arc<GpuCompletion>,
    pub(crate) limit: BatchLimit,
    pub(crate) notifier: SubengineNotifier,
    pub(crate) kind: ResourceKind,
    /// Encoders loaded before the lane resource is built; the pad token of a `Tokens` limit is
    /// taken from the first one.
    pub(crate) encoders: Vec<ModelId>,
}
