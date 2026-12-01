use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RowMetrics {
    pub(crate) cosine_deviation: f64,
    pub(crate) relative_error: f64,
    pub(crate) overlap: f64,
    pub(crate) row_deviation: f64,
}
