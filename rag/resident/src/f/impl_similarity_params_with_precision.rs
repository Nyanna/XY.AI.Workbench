use crate::a::precision::Precision;
use crate::e::similarity_params::SimilarityParams;

impl SimilarityParams {
    fn with_precision(mut self, p: Precision) -> Self {
        self.precision = p;
        self
    }
}
