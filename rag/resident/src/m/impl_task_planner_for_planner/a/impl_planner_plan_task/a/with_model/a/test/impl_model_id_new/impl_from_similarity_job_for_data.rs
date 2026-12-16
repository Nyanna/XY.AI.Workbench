use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data::Sim;
use std::convert::From;

impl From<SimilarityJob> for Data {
    fn from(j: SimilarityJob) -> Self {
        Sim(j)
    }
}
