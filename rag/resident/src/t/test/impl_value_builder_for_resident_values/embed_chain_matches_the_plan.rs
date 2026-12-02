use crate::a::batch_key::BatchKey;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::j::value_builder::ValueBuilder;
use crate::l::late_sink::LateSink;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::plan_steps::plan_steps;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::resident_values::ResidentValues;
use crate::t::write_plan_registry::WritePlanRegistry;

#[test]
fn embed_chain_matches_the_plan() {
    let encoder = [
        OperationKind::Tokenization,
        OperationKind::Embedding,
        OperationKind::Pooling,
        OperationKind::L2Normalization,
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
            expected.push(OperationKind::IndexWrite);
        }
        assert_eq!(kinds, expected);
        assert_eq!(built.step.context.id, TaskId(5));
        assert_eq!(built.step.context.priority, 3);
        let ChainInput::Data(StepOutput::Ram(RamData::TextList(texts))) = &built.step.node.input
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
