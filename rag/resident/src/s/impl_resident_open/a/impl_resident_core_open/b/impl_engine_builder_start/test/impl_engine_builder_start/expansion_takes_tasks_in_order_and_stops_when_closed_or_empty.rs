use crate::a::closed_gate::ClosedGate;
use crate::l::engine_step::EngineStep;
use crate::b::expand_step::ExpandStep;
use crate::n::expansion::Expansion;
use crate::h::expansion_control::ExpansionControl;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::embedding_spec_engine::embedding_specEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::expansion_parts::expansion_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
use std::option::Option::None;

#[test]
fn expansion_takes_tasks_in_order_and_stops_when_closed_or_empty() {
    let log = new_logEngine();
    let (mut expansion, processor, _control, gate) = expansion_parts(&trioEngine(&log), true);
    assert!(! expansion.expand_next());
    let first = processor.submit(embedding_specEngine(), paramsEngine(1), None);
    let second = processor.submit(embedding_specEngine(), paramsEngine(1), None);
    assert!(expansion.expand_next());
    assert_eq!(first.state(), TaskState::Claimed);
    assert_eq!(second.state(), TaskState::Enqueued);
    gate.close();
    assert!(! expansion.expand_next());
    assert_eq!(second.state(), TaskState::Enqueued);
    assert_eq!(processor.task_queue().len(), 1);
}
