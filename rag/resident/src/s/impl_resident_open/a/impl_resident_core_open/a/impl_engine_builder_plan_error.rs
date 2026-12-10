use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::c::plan_error::PlanError;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option::Some;
use std::sync::Arc;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Maps an expansion error to the task error for tasks the Planner already claimed.
    pub(crate) fn plan_error(mut self, f: Arc<dyn Fn(&PlanError) -> E + Send + Sync>) -> Self {
        self.plan_error = Some(f);
        self
    }
}
