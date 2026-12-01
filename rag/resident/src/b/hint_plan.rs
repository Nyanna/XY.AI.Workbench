use crate::a::span::Span;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HintPlan {
    None,
    Dense(Span),
    Scattered(Vec<Span>),
}
