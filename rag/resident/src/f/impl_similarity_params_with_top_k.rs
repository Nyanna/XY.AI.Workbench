use crate::e::similarity_params::SimilarityParams;

impl SimilarityParams {
    pub(crate) fn with_top_k(mut self, k: usize) -> Self {
        self.top_k = k;
        self
    }
}
