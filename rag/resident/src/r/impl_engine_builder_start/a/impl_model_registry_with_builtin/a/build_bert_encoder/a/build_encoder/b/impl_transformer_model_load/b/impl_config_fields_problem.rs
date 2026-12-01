use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::config_fields::ConfigFields;
use crate::a::transformer_error::TransformerError;
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::load_error_transformer::load_errorTransformer;

impl ConfigFields<'_> {
    pub(crate) fn problem(&self, key: &str, why: &str) -> TransformerError {
        load_errorTransformer(format!("Config {}: Feld \"{key}\" {why}", self.path))
    }
}
