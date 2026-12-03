use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::k::cpu_context::CpuContext;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::e5_subengine::e5_subengine;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::test_lane::test_lane;
use crate::t::tokenize_texts::tokenize_texts;
use std::time::Instant;

/// One Embedding step per entry of `tasks` (already prefixed texts), tokenized by the e5 CPU
/// tokenizer; returns the steps, their task handles and the pad token id.
pub(crate) fn token_steps(tasks: &[&[&str]]) -> (Vec<ResidentStep>, Vec<ResidentTaskHandle>, u32) {
    let sub = e5_subengine();
    let lane = test_lane();
    let ctx = CpuContext::new(&sub, &lane);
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
    (steps, handles, pad)
}
