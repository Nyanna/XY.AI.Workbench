use crate::a::scoring::Scoring;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option;

/// Inverse of the `Debug` names the expander writes into `OperationConfig::scorer`.
pub(crate) fn parse_scoring(name: &str) -> Option<Scoring> {
    [Scoring::Cosine, Scoring::DotProduct, Scoring::NegEuclidean]
        .into_iter()
        .find(|scoring| format!("{scoring:?}") == name)
}
