use crate::a::model_id::ModelId;
use std::convert::Into;
use std::string::String;

impl ModelId {
    pub(crate) fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

#[cfg(test)]
#[path = "test/impl_model_id_new.rs"]
mod tests;
