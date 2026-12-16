use crate::b::batch_info::BatchInfo;
use crate::a::batch_key::BatchKey;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::l::late_sink::LateSink;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::h::planned_step::PlannedStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::m::resident_values::ResidentValues;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::g::task_spec::TaskSpec;
use crate::j::value_builder::ValueBuilder;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::plan_steps::plan_steps;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_batch_probe::resident_batch_probe;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use crate::d::ram_data::RamData::TokenSequences;
use crate::f::step_output::StepOutput::Ram;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::take;
use std::ops::Fn;
use std::option::Option::None;
use std::vec::Vec;

#[test]
fn probe_reads_token_lengths_of_the_embedding_step() {
    let data = embed_task(&["a", "b"], None);
    let steps = plan_steps(&data, TaskId(9));
    let task = task_handle(data.clone());
    let values = ResidentValues { late: LateSink::new(), plans: WritePlanRegistry::new() };
    let (mut built, _) = values.build(&task, data.clone(), &data.spec(), &steps);
    let tokens = vec![vec![0, 11, 12, 2], vec![0, 13, 2]];
    built.step.node.output.set(Ram(TokenSequences(tokens))).unwrap();
    let mut rest = take(&mut built.step.rest).into_iter();
    let embedding = rest.next().unwrap().node;
    let payload = StepPayload::new(embedding, TaskContext::new(TaskId(9), 0, 1), rest.collect());
    let info = resident_batch_probe()(&payload).unwrap();
    assert_eq!(info.key, BatchKey(format!("Embedding/{}", e5_model().0)));
    assert_eq!(info.seq_lengths, [4, 3]);
    let pooling = StepPayload::new(
        payload.rest.into_iter().next().unwrap().node,
        TaskContext::new(TaskId(9), 0, 1),
        Vec::new(),
    );
    assert_eq!(resident_batch_probe()(&pooling), None);
}
