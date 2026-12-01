use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::impl_model_descriptor_validate::a::incompatible_model::incompatibleModel;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl ModelDescriptor {
    pub(crate) fn validate(&self) -> Result<(), ModelConfigError> {
        if self.dimension == 0 {
            return Err(incompatibleModel("dimension muss größer als 0 sein".to_string()));
        }
        if self.max_seq_len == 0 {
            return Err(incompatibleModel("max_seq_len muss größer als 0 sein".to_string()));
        }
        check_prefix("query_prefix", &self.query_prefix)?;
        check_prefix("passage_prefix", &self.passage_prefix)?;
        Ok(())
    }
}

pub(crate) fn check_prefix(field: &str, value: &str) -> Result<(), ModelConfigError> {
    if value.is_empty() || value.ends_with(' ') {
        Ok(())
    } else {
        Err(
            incompatibleModel(
                format!("{field} muss mit einem Leerzeichen enden (war: {value:?})"),
            ),
        )
    }
}

#[cfg(test)]
#[path = "test/impl_model_descriptor_validate.rs"]
mod tests;
