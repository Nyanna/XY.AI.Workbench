use crate::a::scoring::Scoring;
use crate::a::scoring::Scoring::Cosine;
use crate::a::scoring::Scoring::DotProduct;
use crate::a::scoring::Scoring::NegEuclidean;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option;

/// Inverse of the `Debug` names the expander writes into `OperationConfig::scorer`.
pub(crate) fn parse_scoring(name: &str) -> Option<Scoring> {
    [Cosine, DotProduct, NegEuclidean]
        .into_iter()
        .find(|scoring| format!("{scoring:?}") == name)
}
