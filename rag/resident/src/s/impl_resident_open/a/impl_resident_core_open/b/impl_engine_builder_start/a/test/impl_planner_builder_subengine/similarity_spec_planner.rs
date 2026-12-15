use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::d::scope::Scope;
use crate::b::scorer_choice::ScorerChoice;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use crate::d::scope::Scope::Subtree;
use crate::g::task_spec::TaskSpec::Similarity;

pub(crate) fn similarity_specPlanner(scorer: ScorerChoice, top_k: usize) -> TaskSpec {
    Similarity(SimilaritySpec {
        params: SimilarityParams::new(IndexId::new("42"))
            .with_top_k(top_k)
            .with_scope(Subtree { root: 7 }),
        model: ModelId::new("ghost"),
        scorer,
    })
}
