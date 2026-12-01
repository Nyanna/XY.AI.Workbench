use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_backend_embedding::MockBackendEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_target::MockTarget;
use crate::a::target_error::TargetError;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::task_fn::task;
use std::convert::Into;
use std::default::Default;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn target_error_and_count_mismatch() {
    let b = MockBackendEmbedding::new();
    let tg = Arc::new(MockTarget {
        fail: true,
        ..Default::default()
    });
    let e = task("a").with_target(tg).run(&b).unwrap_err();
    assert_eq!(e, EmbeddingError::Target(TargetError("nope".into())));
    let tg = Arc::new(MockTarget {
        short: true,
        ..Default::default()
    });
    let e = task(vec!["a".to_string(), "b".to_string()])
        .with_target(tg)
        .run(&b)
        .unwrap_err();
    assert_eq!(e, EmbeddingError::CountMismatch { expected : 2, got : 1 });
}
