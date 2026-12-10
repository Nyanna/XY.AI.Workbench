use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::config_fields::ConfigFields;
use crate::a::transformer_error::TransformerError;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl ConfigFields<'_> {
    pub(crate) fn required_positive(&self, key: &str) -> Result<usize, TransformerError> {
        match self.unsigned(key)? {
            None => Err(self.problem(key, "fehlt")),
            Some(0) => Err(self.problem(key, "muss größer als 0 sein")),
            Some(n) => Ok(n),
        }
    }
}
