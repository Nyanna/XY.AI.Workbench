use crate::a::row_metrics::RowMetrics;
use crate::b::validity::Validity;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Assessment {
    pub(crate) validity: Validity,
    pub(crate) rows: Vec<RowMetrics>,
    pub(crate) worst_deviation: Option<f64>,
}
