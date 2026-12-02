use crate::a::batch_key::BatchKey;
use crate::a::task_id::TaskId;
use crate::b::task_context::TaskContext;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::j::value_builder::ValueBuilder;
use crate::l::late_sink::LateSink;
use crate::t::resident_batch_probe::resident_batch_probe;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::plan_steps::plan_steps;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_values::ResidentValues;
use crate::t::write_plan_registry::WritePlanRegistry;

#[test]
fn probe_reads_token_lengths_of_the_embedding_step() {
    let data = embed_task(&["a", "b"], None);
    let steps = plan_steps(&data, TaskId(9));
    let task = task_handle(data.clone());
    let values = ResidentValues { late: LateSink::new(), plans: WritePlanRegistry::new() };
    let (mut built, _) = values.build(&task, data.clone(), &data.spec(), &steps);
    let tokens = vec![vec![0, 11, 12, 2], vec![0, 13, 2]];
    built.step.node.output.set(StepOutput::Ram(RamData::TokenSequences(tokens))).unwrap();
    let mut rest = std::mem::take(&mut built.step.rest).into_iter();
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
