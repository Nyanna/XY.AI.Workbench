use crate::c::model_descriptor::ModelDescriptor;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::descriptor_tokenizer_path::descriptor_tokenizer_path;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::schema_of::schema_of;

impl TokenizerLoader {
    pub(crate) fn from_descriptor(descriptor: &ModelDescriptor) -> Self {
        Self::from_file(
            descriptor_tokenizer_path(descriptor),
            schema_of(descriptor),
            descriptor.max_seq_len,
        )
    }
}
