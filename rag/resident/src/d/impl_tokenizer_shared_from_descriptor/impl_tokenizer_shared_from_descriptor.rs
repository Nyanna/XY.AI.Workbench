use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer::Tokenizer;
use crate::a::tokenizer_error::TokenizerError;
use std::result::Result;
use std::sync::Arc;

impl Tokenizer {
    pub(crate) fn shared_from_descriptor(
        descriptor: &ModelDescriptor,
    ) -> Result<SharedTokenizer, TokenizerError> {
        Self::from_descriptor(descriptor).map(Arc::new)
    }
}

pub(crate) type SharedTokenizer = Arc<Tokenizer>;

#[cfg(test)]
#[path = "test/impl_tokenizer_shared_from_descriptor.rs"]
mod tests;
