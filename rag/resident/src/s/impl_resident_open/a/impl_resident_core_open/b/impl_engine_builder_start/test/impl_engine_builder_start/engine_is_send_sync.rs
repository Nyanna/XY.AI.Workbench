use crate::o::engine::Engine;
use crate::l::engine_step::EngineStep;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::test_engine::TestEngine;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn engine_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<TestEngine>();
}
