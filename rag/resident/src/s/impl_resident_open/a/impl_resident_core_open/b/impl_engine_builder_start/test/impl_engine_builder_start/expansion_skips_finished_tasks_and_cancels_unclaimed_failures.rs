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
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::entries_engine::entriesEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::expansion_parts::expansion_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
use std::iter::Iterator;
use std::option::Option::None;

#[test]
fn expansion_skips_finished_tasks_and_cancels_unclaimed_failures() {
    let log = new_logEngine();
    let (mut expansion, processor, _control, _gate) = expansion_parts(&trioEngine(&log), true);
    let cancelled = processor.submit(embedding_specEngine(), paramsEngine(1), None);
    assert!(cancelled.cancel());
    assert!(expansion.expand_next());
    assert_eq!(cancelled.state(), TaskState::Cancelled);
    assert!(entriesEngine(& log).iter().all(|e | ! e.ends_with(":activate")));
    assert!(processor.task_queue().is_empty());
    let (mut idle_expansion, idle_processor, _c, _g) = expansion_parts(&[], false);
    let unplanned = idle_processor.submit(embedding_specEngine(), paramsEngine(1), None);
    assert!(idle_expansion.expand_next());
    assert_eq!(unplanned.state(), TaskState::Cancelled);
}
