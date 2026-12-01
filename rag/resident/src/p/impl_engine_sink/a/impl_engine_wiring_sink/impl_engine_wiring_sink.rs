use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::l::engine_sink::EngineSink;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::c::notification_topology::NotificationTopology;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::l::planner_handle::PlannerHandle;
use crate::i::processor::Processor;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::k::step_sink::StepSink;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

impl<D, T, E, V, R, OE> EngineWiring<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Clone + Send + Sync + 'static,
    V: From<EngineStep<D, E>> + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Sink that pushes follow-up steps into the Engine's operations queues.
    pub(crate) fn sink(&self) -> Arc<StepSink<D, E>> {
        EngineSink::new(
            &self.planner,
            &self.processor,
            &self.topology,
            &self.plan_error,
            &self.batch_probe,
        )
    }
}
