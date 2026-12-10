#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::counting_index::CountingIndex;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::a::index_id::IndexId;
use crate::l::late_sink::LateSink;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::base_engine::baseEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_error::start_error;
use std::boxed::Box;
use std::clone::Clone;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn duplicate_index_ids_fail_before_anything_is_created() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let late = LateSink::new();
    let e = start_error(
        baseEngine(&late)
            .subengine_with(
                "gpu",
                Box::new(move |_| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    Err("unused".to_string())
                }),
            )
            .index(IndexId::new("a"), CountingIndex::new())
            .index(IndexId::new("b"), CountingIndex::new())
            .index(IndexId::new("a"), CountingIndex::new())
            .start(),
    );
    assert_eq!(e, EngineError::DuplicateIndex("a".to_string()));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
