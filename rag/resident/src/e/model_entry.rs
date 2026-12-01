use crate::a::resource_key_type::ResourceKey;
use crate::d::text_preprocessor::TextPreprocessor;

pub(crate) struct ModelEntry {
    pub(crate) preprocessor: TextPreprocessor,
    pub(crate) encoder_key: ResourceKey,
    pub(crate) tokenizer_key: ResourceKey,
}
