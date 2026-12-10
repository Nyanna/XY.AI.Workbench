use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::descriptor_tokenizer_path::descriptor_tokenizer_path;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::schema_of::schema_of;
use std::result::Result;

impl LoadedTokenizer {
    pub(crate) fn from_descriptor(
        descriptor: &ModelDescriptor,
    ) -> Result<Self, TokenizerLoadError> {
        Self::from_file(
            &descriptor_tokenizer_path(descriptor),
            schema_of(descriptor),
            descriptor.max_seq_len,
        )
    }
}
