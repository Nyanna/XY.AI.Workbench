#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::counting_index::CountingIndex;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::l::late_sink::LateSink;
use crate::k::planner::Planner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::f::step_output::StepOutput;
use crate::f::subengine::Subengine;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::base_engine::baseEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::entries_engine::entriesEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::Ord;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn start_creates_no_resources_and_registers_indexes() {
    let log = new_logEngine();
    let [cpu, gpu, shared] = trioEngine(&log);
    let first = CountingIndex::new();
    let second = CountingIndex::new();
    let late = LateSink::new();
    let gpu_probe = gpu.clone();
    let engine = baseEngine(&late)
        .subengine(cpu.clone())
        .subengine_with("gpu", Box::new(move |_| Ok(gpu_probe as Arc<dyn Subengine>)))
        .subengine(shared.clone())
        .index(IndexId::new("b"), first.clone())
        .index(IndexId::new("a"), second.clone())
        .start()
        .unwrap();
    assert_eq!(entriesEngine(& log), ["cpu:start", "gpu:start", "shared:start"]);
    assert!(engine.is_running());
    assert_eq!(engine.index_ids(), [IndexId::new("b"), IndexId::new("a")]);
    let mut planned = engine.planner().indexes();
    planned.sort_by(|x, y| x.as_str().cmp(y.as_str()));
    assert_eq!(planned, [IndexId::new("a"), IndexId::new("b")]);
    let got = engine.index(&IndexId::new("b")).unwrap();
    let expected: Arc<dyn Index> = first.clone();
    assert!(Arc::ptr_eq(& got, & expected));
    assert!(engine.index(& IndexId::new("zzz")).is_none());
    assert_eq!(first.calls() + second.calls(), 0);
    assert_eq!(engine.is_index_loaded(& IndexId::new("a")), Some(false));
    assert_eq!(engine.is_index_loaded(& IndexId::new("b")), Some(false));
    assert_eq!(engine.is_index_loaded(& IndexId::new("zzz")), None);
    assert_eq!(cpu.activations() + gpu.activations() + shared.activations(), 0);
    shared.loaded.store(true, Ordering::SeqCst);
    assert_eq!(engine.is_index_loaded(& IndexId::new("a")), Some(true));
    assert_eq!(first.calls() + second.calls(), 0);
}
