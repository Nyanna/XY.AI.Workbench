use crate::a::scoring::Scoring;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ScorerChoice {
    Vector(Scoring),
    CrossEncoder(String),
}
