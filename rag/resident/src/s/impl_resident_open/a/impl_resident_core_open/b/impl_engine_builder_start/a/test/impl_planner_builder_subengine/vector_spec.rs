use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::similarity_spec_planner::similarity_specPlanner;
use crate::a::scoring::Scoring::Cosine;
use crate::b::scorer_choice::ScorerChoice::Vector;

pub(crate) fn vector_spec() -> TaskSpec {
    similarity_specPlanner(Vector(Cosine), 5)
}
