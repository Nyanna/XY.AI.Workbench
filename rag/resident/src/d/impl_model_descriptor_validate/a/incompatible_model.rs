use crate::a::model_config_error::ModelConfigError;
use std::string::String;
use crate::a::model_config_error::ModelConfigError::Incompatible;

pub(crate) fn incompatibleModel(reason: String) -> ModelConfigError {
    Incompatible {
        reason,
    }
}
