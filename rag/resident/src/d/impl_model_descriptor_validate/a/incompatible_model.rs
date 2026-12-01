use crate::a::model_config_error::ModelConfigError;
use std::string::String;

pub(crate) fn incompatibleModel(reason: String) -> ModelConfigError {
    ModelConfigError::Incompatible {
        reason,
    }
}
