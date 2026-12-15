use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::f::subengine::Subengine;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::base_engine::baseEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::entries_engine::entriesEngine;
use crate::a::lock::lock;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
use std::boxed::Box;
use std::clone::Clone;
use std::ops::Index;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn factories_share_the_engine_queues() {
    let late = LateSink::new();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    let log = new_logEngine();
    let probe = Arc::new(
        Probe::new("cpu", Cpu, &[Tokenizer], &log),
    );
    let engine = baseEngine(&late)
        .subengine_with(
            "cpu",
            Box::new(move |wiring| {
                lock(&sink)
                    .push((
                        wiring.ops_queue(Cpu),
                        wiring.ops_queue(Cpu),
                    ));
                lock(&sink)
                    .push((
                        wiring.ops_queue(Gpu),
                        wiring.ops_queue(Shared),
                    ));
                Ok(probe as Arc<dyn Subengine>)
            }),
        )
        .start()
        .unwrap();
    let seen = lock(&seen);
    assert!(Arc::ptr_eq(& seen[0].0, & seen[0].1));
    assert!(! Arc::ptr_eq(& seen[1].0, & seen[1].1));
    assert!(Arc::ptr_eq(& seen[0].0, & engine.wiring().ops_queue(QueueKind::Cpu)));
    assert_eq!(entriesEngine(& log), ["cpu:start"]);
}
