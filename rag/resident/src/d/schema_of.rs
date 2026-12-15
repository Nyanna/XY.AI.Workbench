use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_schema::TokenizerSchema;
use std::clone::Clone;

pub(crate) fn schema_of(descriptor: &ModelDescriptor) -> TokenizerSchema {
    TokenizerSchema {
        query_prefix: descriptor.query_prefix.clone(),
        passage_prefix: descriptor.passage_prefix.clone(),
    }
}
