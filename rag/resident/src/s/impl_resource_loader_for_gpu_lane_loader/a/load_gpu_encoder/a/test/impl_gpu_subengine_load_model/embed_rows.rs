use crate::f::batch_runner::BatchRunner;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::o::encode_runner::EncodeRunner;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::b::index_write_request::IndexWriteRequest;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::d::lease_resource::LeaseResource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::model_id::ModelId;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_lane::test_lane;
use crate::r::impl_batch_runner_for_tokenize_runner::a::tokenize_step::a::tokenize_texts::tokenize_texts::tokenize_texts;
use crate::g::chain_input::ChainInput::Data;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::d::ram_data::RamData::TokenSequences;
use crate::f::step_output::StepOutput::Ram;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::time::Instant;
use std::vec::Vec;

/// Runs one Embedding step per entry of `tasks` (already prefixed texts) as one batch and
/// returns the task outputs in order.
pub(crate) fn embed_rows(
    runner: &EncodeRunner,
    sub: &CpuSubengine,
    tasks: &[&[&str]],
) -> Vec<Result<RamData, ResidentTaskError>> {
    let mut lane = test_lane();
    let ctx = CpuContext::new(sub, &lane);
    let model = e5_model();
    let lease = ctx.tokenizer(&model).unwrap();
    let pad = lease.handle().pad_token_id();
    lease.release(Instant::now());
    let mut steps = Vec::new();
    let mut handles = Vec::new();
    for (i, texts) in tasks.iter().enumerate() {
        let owned: Vec<String> = texts.iter().map(|t| t.to_string()).collect();
        let tokens = tokenize_texts(&ctx, &model, &owned, "", None).unwrap();
        let input = Data(Ram(TokenSequences(tokens)));
        let data = embed_task(texts, None);
        let (step, task) = single_step(&data, TaskId(i as u64 + 1), Embedding, input);
        steps.push(step);
        handles.push(task);
    }
    let mut batch = exec_batch(steps, Some(pad));
    runner.run(&mut lane, &mut batch);
    handles.iter().map(task_output).collect()
}
