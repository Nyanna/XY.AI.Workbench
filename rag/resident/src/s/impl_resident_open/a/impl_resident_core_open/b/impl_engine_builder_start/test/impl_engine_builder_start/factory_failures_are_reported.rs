use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::l::late_sink::LateSink;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::f::subengine::Subengine;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::base_engine::baseEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::entries_engine::entriesEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_error::start_error;
use std::boxed::Box;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::Arc;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn factory_failures_are_reported() {
    let late = LateSink::new();
    let e = start_error(
        baseEngine(&late).subengine_with("gpu", Box::new(|_| Err("boom".to_string()))).start(),
    );
    assert_eq!(
        e, EngineError::Subengine { name : "gpu".to_string(), reason : "boom"
        .to_string(), }
    );
    let log = new_logEngine();
    let probe = Arc::new(
        Probe::new("other", Cpu, &[Tokenizer], &log),
    );
    let e = start_error(
        baseEngine(&late)
            .subengine_with("gpu", Box::new(move |_| Ok(probe as Arc<dyn Subengine>)))
            .start(),
    );
    assert!(matches!(e, EngineError::Subengine { ref name, .. } if name == "gpu"));
    assert!(entriesEngine(& log).is_empty());
}
