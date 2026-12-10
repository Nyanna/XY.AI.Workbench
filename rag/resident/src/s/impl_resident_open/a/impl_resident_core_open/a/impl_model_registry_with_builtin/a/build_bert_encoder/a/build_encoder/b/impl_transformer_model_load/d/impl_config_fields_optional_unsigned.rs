use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::config_fields::ConfigFields;
use crate::a::transformer_error::TransformerError;
use std::result::Result::Ok;
use std::result::Result;

impl ConfigFields<'_> {
    pub(crate) fn optional_unsigned(
        &self,
        key: &str,
        default: usize,
    ) -> Result<usize, TransformerError> {
        Ok(self.unsigned(key)?.unwrap_or(default))
    }
}
