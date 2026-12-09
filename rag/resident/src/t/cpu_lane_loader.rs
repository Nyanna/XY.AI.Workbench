use crate::a::batch_limit::BatchLimit;
use crate::a::model_id::ModelId;
use crate::a::pull_filter::PullFilter;
use crate::a::resource_kind::ResourceKind;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::d::queue::Queue;
use crate::f::batch_runner::BatchRunner;
use crate::h::op_meta::OpMeta;
use crate::j::cpu_subengine::CpuSubengine;
use crate::t::resident_engine_types::ResidentStep;
use std::option::Option;
use std::sync::Arc;
use crate::d::background_pool::BackgroundPool;
use std::sync::Weak;
/// Loader of the lane resource of one CPU resource key. Every load builds a fresh lane
/// resource, so the key loads again after an eviction.
pub(crate) struct CpuLaneLoader {
    pub(crate) sub: Arc<CpuSubengine>,
    pub(crate) runner: Arc<dyn BatchRunner<ResidentStep>>,
    pub(crate) own: Arc<Queue<OpMeta, ResidentStep, (), ()>>,
    pub(crate) shared: Option<Arc<Queue<OpMeta, ResidentStep, (), ()>>>,
    pub(crate) filter: PullFilter<OpMeta>,
    pub(crate) limit: BatchLimit,
    pub(crate) notifier: SubengineNotifier,
    pub(crate) kind: ResourceKind,
    pub(crate) executor: Option<Weak<BackgroundPool>>,
    /// Set for encoder resources: the pad token of a `Tokens` limit is taken from this
    /// model's tokenizer at load time.
    pub(crate) pad_model: Option<ModelId>,
}
