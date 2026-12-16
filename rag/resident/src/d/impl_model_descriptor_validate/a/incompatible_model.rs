use crate::a::model_config_error::ModelConfigError;
use crate::a::model_config_error::ModelConfigError::Incompatible;
use std::string::String;

pub(crate) fn incompatibleModel(reason: String) -> ModelConfigError {
    Incompatible {
        reason,
    }
}
