use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::similarity_spec_planner::similarity_specPlanner;

pub(crate) fn vector_spec() -> TaskSpec {
    similarity_specPlanner(ScorerChoice::Vector(Scoring::Cosine), 5)
}
