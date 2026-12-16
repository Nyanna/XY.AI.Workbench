use crate::a::pooling::Pooling;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

pub(crate) fn pooling_from_text(s: &str) -> Option<Pooling> {
    match s {
        "masked_mean" => Some(Mean),
        "per_token" => Some(PerToken),
        _ => None,
    }
}
