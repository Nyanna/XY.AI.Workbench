use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::config_fields::ConfigFields;
use crate::a::transformer_error::TransformerError;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;

impl ConfigFields<'_> {
    pub(crate) fn optional_float(&self, key: &str, default: f64) -> Result<f64, TransformerError> {
        match self.present(key) {
            None => Ok(default),
            Some(v) => {
                v.as_f64()
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| self.problem(key, "ist keine endliche Zahl"))
            }
        }
    }
}
