use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReportError {
    MissingSearchParams,
}

#[cfg(test)]
#[path = "test/report_error.rs"]
mod tests;
