use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::config_fields::ConfigFields;
use crate::a::transformer_error::TransformerError;
use std::convert::TryFrom;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;

impl ConfigFields<'_> {
    pub(crate) fn unsigned(&self, key: &str) -> Result<Option<usize>, TransformerError> {
        match self.present(key) {
            None => Ok(None),
            Some(v) => {
                v.as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .map(Some)
                    .ok_or_else(|| {
                        self.problem(key, "ist keine nicht-negative Ganzzahl")
                    })
            }
        }
    }
}
