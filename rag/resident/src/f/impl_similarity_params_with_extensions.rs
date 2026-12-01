use crate::a::extensions::Extensions;
use crate::e::similarity_params::SimilarityParams;

impl SimilarityParams {
    fn with_extensions(mut self, e: Extensions) -> Self {
        self.extensions = e;
        self
    }
}
