use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::j::cpu_subengine::CpuSubengine;
use crate::k::cpu_context::CpuContext;
use crate::t::encode_runner::EncodeRunner;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_lane::test_lane;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::tokenize_texts::tokenize_texts;
use std::time::Instant;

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
        let input = ChainInput::Data(StepOutput::Ram(RamData::TokenSequences(tokens)));
        let data = embed_task(texts, None);
        let (step, task) = single_step(&data, TaskId(i as u64 + 1), OperationKind::Embedding, input);
        steps.push(step);
        handles.push(task);
    }
    let mut batch = exec_batch(steps, Some(pad));
    runner.run(&mut lane, &mut batch);
    handles.iter().map(task_output).collect()
}
