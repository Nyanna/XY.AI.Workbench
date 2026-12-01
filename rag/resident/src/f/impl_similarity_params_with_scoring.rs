use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;

impl SimilarityParams {
    pub(crate) fn with_scoring(mut self, s: Scoring) -> Self {
        self.scoring = s;
        self
    }
}
