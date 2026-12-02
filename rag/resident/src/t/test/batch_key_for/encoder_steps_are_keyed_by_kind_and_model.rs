use crate::a::batch_key::BatchKey;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::t::batch_key_for::batch_key_for;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::plan_steps::plan_steps;
use crate::t::resident_fixtures::search_task::search_task;
use crate::t::resident_fixtures::write_request::write_request;

#[test]
fn encoder_steps_are_keyed_by_kind_and_model() {
    let model = e5_model();
    let mut steps = plan_steps(&embed_task(&["a"], Some(write_request(1))), TaskId(1));
    steps.extend(plan_steps(&search_task(3), TaskId(2)));
    for step in &steps {
        let key = batch_key_for(&step.planned);
        match step.planned.kind() {
            OperationKind::Tokenization => {
                assert_eq!(key, Some(BatchKey(format!("Tokenization/{}", model.0))));
            }
            OperationKind::Embedding => {
                assert_eq!(key, Some(BatchKey(format!("Embedding/{}", model.0))));
            }
            other => assert_eq!(key, None, "{other:?}"),
        }
    }
}
