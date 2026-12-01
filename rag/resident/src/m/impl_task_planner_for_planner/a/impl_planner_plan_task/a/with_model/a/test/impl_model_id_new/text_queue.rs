#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use crate::f::similarity_report::SimilarityReport;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::report_of::report_of;

pub(crate) fn text_queue() -> MockQueue {
    MockQueue::new(|d, n| match (d, n) {
        (Data::Embed(_), _) => Reply::Done(Out::Vectors(vec![vec![1.0, 0.0]])),
        (Data::Sim(_), 1) => Reply::Done(Out::Report(report_of(&[3, 1, 2]))),
        (Data::Sim(_), _) => Reply::Done(Out::Report(report_of(&[1, 3]))),
        _ => Reply::Cancel,
    })
}
