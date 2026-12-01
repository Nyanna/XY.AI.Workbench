use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

impl<D, T, E, V, R, OE> EngineWiring<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Shareable handle to the Processor's ops queue of `kind`; the same instance on every call.
    pub(crate) fn ops_queue(&self, kind: QueueKind) -> Arc<Queue<OpMeta, V, R, OE>> {
        Arc::clone(self.processor.ops_queue_arc(kind))
    }
}
