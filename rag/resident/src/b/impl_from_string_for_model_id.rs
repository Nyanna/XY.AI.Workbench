use crate::a::model_id::ModelId;
use std::convert::From;
use std::string::String;

impl From<String> for ModelId {
    fn from(s: String) -> Self {
        Self(s)
    }
}
