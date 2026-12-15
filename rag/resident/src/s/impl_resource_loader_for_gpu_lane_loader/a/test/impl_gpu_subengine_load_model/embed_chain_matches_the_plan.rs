use crate::b::batch_info::BatchInfo;
use crate::a::batch_key::BatchKey;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::l::late_sink::LateSink;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::h::planned_step::PlannedStep;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::m::resident_values::ResidentValues;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::g::task_spec::TaskSpec;
use crate::j::value_builder::ValueBuilder;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::plan_steps::plan_steps;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use std::clone::Clone;
use std::convert::From;
use std::iter::Extend;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::d::ram_data::RamData::TextList;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

#[test]
fn embed_chain_matches_the_plan() {
    let encoder = [
        Tokenization,
        Embedding,
        Pooling,
        L2Normalization,
    ];
    for (target, expect_write) in [(None, false), (Some(write_request(2)), true)] {
        let data = embed_task(&["abc", "de"], target);
        let steps = plan_steps(&data, TaskId(5));
        let plans = WritePlanRegistry::new();
        let values = ResidentValues { late: LateSink::new(), plans: plans.clone() };
        let task = task_handle(data.clone());
        let (built, batch) = values.build(&task, data.clone(), &data.spec(), &steps);
        let mut kinds = vec![built.step.node.operation.kind()];
        kinds.extend(built.step.rest.iter().map(|s| s.node.operation.kind()));
        let mut expected = encoder.to_vec();
        if expect_write {
            expected.push(IndexWrite);
        }
        assert_eq!(kinds, expected);
        assert_eq!(built.step.context.id, TaskId(5));
        assert_eq!(built.step.context.priority, 3);
        let Data(Ram(TextList(texts))) = &built.step.node.input
        else {
            panic!("first step must receive the texts");
        };
        assert_eq!(texts, &["abc", "de"]);
        let batch = batch.unwrap();
        assert_eq!(batch.key, BatchKey(format!("Tokenization/{}", e5_model().0)));
        assert_eq!(batch.seq_lengths, [3, 2]);
        assert_eq!(plans.len(), usize::from(expect_write));
        assert_eq!(plans.take(TaskId(5)).is_some(), expect_write);
    }
}
