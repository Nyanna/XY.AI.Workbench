use crate::a::d_type::DType;
use crate::a::model_id::ModelId;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;

/// The encoder registered for `dtype`, else the first registration.
pub(crate) fn gpu_encoder_for(encoders: &[(DType, ModelId)], dtype: Option<DType>) -> Option<&ModelId> {
    encoders
        .iter()
        .find(|(registered, _)| Some(*registered) == dtype)
        .or_else(|| encoders.first())
        .map(|(_, model)| model)
}

#[cfg(test)]
#[path = "test/gpu_encoder_for.rs"]
mod tests;
