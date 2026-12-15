use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::d::scope::Scope;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use crate::a::scoring::Scoring::Cosine;
use crate::b::scorer_choice::ScorerChoice::Vector;
use crate::d::scope::Scope::Subtree;
use crate::g::task_spec::TaskSpec::Similarity;

pub(crate) fn similarity_specEngine() -> TaskSpec {
    Similarity(SimilaritySpec {
        params: SimilarityParams::new(IndexId::new("42"))
            .with_top_k(5)
            .with_scope(Subtree { root: 7 }),
        model: ModelId::new("ghost"),
        scorer: Vector(Cosine),
    })
}
