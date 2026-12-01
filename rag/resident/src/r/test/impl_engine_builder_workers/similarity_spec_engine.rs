use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::d::scope::Scope;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;

pub(crate) fn similarity_specEngine() -> TaskSpec {
    TaskSpec::Similarity(SimilaritySpec {
        params: SimilarityParams::new(IndexId::new("42"))
            .with_top_k(5)
            .with_scope(Scope::Subtree { root: 7 }),
        model: ModelId::new("ghost"),
        scorer: ScorerChoice::Vector(Scoring::Cosine),
    })
}
