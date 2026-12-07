use crate::a::closed_gate::ClosedGate;
use crate::g::deferred_subengine::DeferredSubengine;
use crate::n::engine_wiring::EngineWiring;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::a::notifier_worker::NotifierWorker;
use crate::k::planner::Planner;
use crate::m::proc::Proc;
use crate::f::subengine::Subengine;
use crate::d::worker_pool::WorkerPool;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::abort_step::AbortStep;
use crate::j::subengine_handle::SubengineHandle;
pub(crate) struct Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static,
{
    pub(crate) processor: Arc<Proc<D, T, E, V, R, OE>>,
    pub(crate) planner: Arc<Planner<D, T, E, V>>,
    pub(crate) wiring: EngineWiring<D, T, E, V, R, OE>,
    pub(crate) notifier: NotifierWorker,
    pub(crate) gate: Arc<ClosedGate>,
    pub(crate) indexes: Vec<(IndexId, Arc<dyn Index>)>,
    pub(crate) subengines: Mutex<Vec<Arc<dyn Subengine>>>,
    pub(crate) deferred: Vec<Arc<DeferredSubengine>>,
    pub(crate) routes: Arc<Vec<SubengineHandle>>,
    pub(crate) pool: Mutex<Option<WorkerPool>>,
    pub(crate) shutdown_done: Mutex<bool>,
}
