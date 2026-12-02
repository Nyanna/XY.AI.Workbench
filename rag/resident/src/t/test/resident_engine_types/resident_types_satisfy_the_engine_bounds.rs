use crate::f::step_output::StepOutput;
use crate::l::engine_step::EngineStep;
use crate::t::resident_engine_types::ResidentEngineBuilder;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use std::fmt::Debug;
use std::fmt::Display;

#[test]
fn resident_types_satisfy_the_engine_bounds() {
    fn engine_sink_bounds<D, T, E, V>()
    where
        D: Send + 'static,
        T: Send + Sync + 'static,
        E: Clone + Debug + Display + Send + Sync + 'static,
        V: From<EngineStep<D, E>> + Send + 'static,
    {}
    fn shared<X: Clone + Send + Sync + 'static>() {}
    engine_sink_bounds::<ResidentTask, StepOutput, ResidentTaskError, ResidentStep>();
    shared::<ResidentTask>();
    let builder = ResidentEngineBuilder::new();
    assert!(builder.models.is_empty());
    assert!(builder.resolver.is_none() && builder.values.is_none());
}
