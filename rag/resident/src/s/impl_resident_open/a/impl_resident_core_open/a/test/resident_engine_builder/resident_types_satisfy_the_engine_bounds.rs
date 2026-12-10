use crate::q::engine_builder::EngineBuilder;
use crate::l::engine_step::EngineStep;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_engine_builder::ResidentEngineBuilder;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use std::clone::Clone;
use std::convert::From;
use std::fmt::Debug;
use std::fmt::Display;
use std::marker::Send;
use std::marker::Sync;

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
