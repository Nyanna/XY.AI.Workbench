use crate::a::model_id::ModelId;
use std::borrow::ToOwned;
use std::convert::From;

impl From<&str> for ModelId {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}
