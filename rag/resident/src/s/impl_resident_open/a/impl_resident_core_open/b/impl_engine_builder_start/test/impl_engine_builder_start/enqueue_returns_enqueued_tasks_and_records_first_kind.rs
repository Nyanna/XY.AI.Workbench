use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::release_on_drop::ReleaseOnDrop;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::blocked_fixture::blocked_fixture;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::embedding_spec_engine::embedding_specEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::foreign_spec::foreign_spec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::pending_first_kinds::pending_first_kinds;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::similarity_spec_engine::similarity_specEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::wait_until_engine::wait_untilEngine;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn enqueue_returns_enqueued_tasks_and_records_first_kind() {
    let (engine, cpu, _release) = blocked_fixture();
    let first = engine.enqueue_embedding(embedding_specEngine(), paramsEngine(1)).unwrap();
    wait_untilEngine(|| cpu.activations() >= 1);
    assert_eq!(first.state(), TaskState::Claimed);
    let generic = engine.enqueue(foreign_spec(), paramsEngine(2)).unwrap();
    let embedding = engine.enqueue_embedding(embedding_specEngine(), paramsEngine(3)).unwrap();
    let similarity = engine.enqueue_similarity(similarity_specEngine(), paramsEngine(4)).unwrap();
    for (task, priority) in [(&generic, 2), (&embedding, 3), (&similarity, 4)] {
        assert_eq!(task.state(), TaskState::Enqueued);
        assert_eq!(task.params().priority, paramsEngine(priority).priority);
    }
    assert_eq!(
        pending_first_kinds(& engine), [None, Some(ResourceKind::Tokenizer), None]
    );
}
