use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Shared;
use std::thread::spawn;
use crate::b::batch_info::BatchInfo;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::b::idle_notification::IdleNotification;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::gpu_idle::gpu_idle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::queues_fn::queues;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_expansions_share_one_planner() {
    let log = new_logPlanner();
    let values = ChainBuilder::new(None);
    let planner = Arc::new(startedPlanner(&trioPlanner(&log), &values));
    planner.set_idle(gpu_idle());
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let planner = planner.clone();
            spawn(move || {
                let task = new_taskPlanner(embedding_specPlanner("m", Some("idx")));
                let ops = planner.expand(&task).unwrap();
                (ops.len(), queues(&ops[0]))
            })
        })
        .collect();
    for handle in handles {
        let (len, placed) = handle.join().unwrap();
        assert_eq!(len, 1);
        assert_eq!(placed, [Cpu, Shared, Shared, Shared, Shared]);
    }
    assert_eq!(values.built(), 8);
}
