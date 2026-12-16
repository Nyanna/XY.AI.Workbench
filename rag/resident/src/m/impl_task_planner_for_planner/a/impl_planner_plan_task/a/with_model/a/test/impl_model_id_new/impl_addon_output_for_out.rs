use crate::i::text_query_fn::a::addon_output::AddonOutput;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::f::similarity_report::SimilarityReport;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out::Report;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out::Vectors;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

impl AddonOutput for Out {
    fn embeddings(&self) -> Option<&[Vec<f32>]> {
        match self {
            Vectors(v) => Some(v),
            _ => None,
        }
    }

    fn similarity_report(&self) -> Option<&SimilarityReport> {
        match self {
            Report(r) => Some(r),
            _ => None,
        }
    }
}
