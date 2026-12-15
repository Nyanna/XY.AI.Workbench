use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::counting_index::CountingIndex;
use crate::q::engine_builder::EngineBuilder;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::a::index_id::IndexId;
use crate::l::late_sink::LateSink;
use crate::a::pool_config::PoolConfig;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::base_engine::baseEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::entries_engine::entriesEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
use std::boxed::Box;
use std::clone::Clone;
use std::mem::drop;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn builder_creates_nothing_before_start() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let log = new_logEngine();
    let probe = Arc::new(
        Probe::new("cpu", Cpu, &[Tokenizer], &log),
    );
    let late = LateSink::new();
    let builder = baseEngine(&late)
        .subengine(probe)
        .subengine_with(
            "gpu",
            Box::new(move |_| {
                counter.fetch_add(1, SeqCst);
                Err("unused".to_string())
            }),
        )
        .index(IndexId::new("a"), CountingIndex::new())
        .workers(PoolConfig {
            min_workers: 3,
            max_workers: Some(3),
        });
    drop(builder);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(entriesEngine(& log).is_empty());
}
