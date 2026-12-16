use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_config_error::ModelConfigError::Incompatible;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::String;

pub(crate) fn reason(d: &ModelDescriptor) -> String {
    match d.validate() {
        Err(Incompatible { reason }) => reason,
        Ok(()) => String::new(),
    }
}
