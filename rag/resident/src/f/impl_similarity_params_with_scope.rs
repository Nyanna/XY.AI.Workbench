use crate::d::scope::Scope;
use crate::e::similarity_params::SimilarityParams;

impl SimilarityParams {
    pub(crate) fn with_scope(mut self, s: Scope) -> Self {
        self.scope = s;
        self
    }
}
