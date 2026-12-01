use crate::a::model_id::ModelId;
use crate::b::scorer_choice::ScorerChoice;
use crate::e::similarity_params::SimilarityParams;
use std::clone::Clone;

#[derive(Clone, Debug)]
pub(crate) struct SimilaritySpec {
    pub(crate) params: SimilarityParams,
    pub(crate) model: ModelId,
    pub(crate) scorer: ScorerChoice,
}
