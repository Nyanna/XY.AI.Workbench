use crate::a::abort_step::AbortStep;
use crate::a::closed_gate::ClosedGate;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::a::notifier_worker::NotifierWorker;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
use crate::i::processor::Processor;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::PoisonError;
use crate::b::engine_error::EngineError::ShutDown;

impl<D, T, E, V, R, OE> Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    pub(crate) fn submit(
        &self,
        data: D,
        params: TaskParams,
        first_kind: Option<ResourceKind>,
    ) -> Result<Task<D, T, E>, EngineError> {
        let _open = self.gate.gate.read().unwrap_or_else(PoisonError::into_inner);
        if self.gate.is_closed() {
            return Err(ShutDown);
        }
        let task = self.processor.submit(data, params, first_kind);
        self.notifier.notify();
        Ok(task)
    }
}
