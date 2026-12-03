use crate::a::precision::Precision;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
#[cfg(test)]
use crate::g::impl_similarity_params_rerank::impl_similarity_params_rerank::tests::params_similarity::paramsSimilarity;
#[test]
fn defaults() {
    let p = paramsSimilarity();
    assert_eq!(p.top_k, 10);
    assert_eq!(p.scoring, Scoring::Cosine);
    assert_eq!(p.precision, Precision::MOST_PRECISE);
    assert_eq!(p.scope, Scope::All);
}
