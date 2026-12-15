use crate::a::closed_gate::ClosedGate;
use crate::l::engine_step::EngineStep;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::expand_step::ExpandStep;
use crate::n::expansion::Expansion;
use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::i::processor::Processor;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
use crate::a::task_state::TaskState;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::embedding_spec_engine::embedding_specEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::expansion_parts::expansion_parts;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn expansion_prefers_tasks_of_underserved_resources() {
    let log = new_logEngine();
    let (mut expansion, processor, control, _gate) = expansion_parts(&trioEngine(&log), true);
    let plain = processor.submit(embedding_specEngine(), paramsEngine(1), None);
    let wanted = processor
        .submit(embedding_specEngine(), paramsEngine(1), Some(Tokenizer));
    let notice = IdleNotice {
        key: "k".to_string(),
        kind: Scorer,
        requirements: ResourceRequirements::new(
            Scorer,
            Any,
        ),
    };
    control
        .report_iteration(
            Tokenizer,
            &IterationOutcome {
                idle: vec![notice],
                ..Default::default()
            },
        );
    assert_eq!(control.underserved(), [ResourceKind::Tokenizer]);
    assert!(expansion.expand_next());
    assert_eq!(wanted.state(), TaskState::Claimed);
    assert_eq!(plain.state(), TaskState::Enqueued);
    assert!(expansion.expand_next());
    assert_eq!(plain.state(), TaskState::Claimed);
}
