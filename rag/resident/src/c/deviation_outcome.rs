use crate::b::validity::Validity;
use std::clone::Clone;
use std::cmp::PartialEq;

/// Deviation against the reference for one combination.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum DeviationOutcome {
    /// `Valid`; `deviation` is the worst deviation.
    Measured { deviation: f64, validity: Validity },
    /// Any other validity, or a combination that cannot be processed.
    Incompatible { validity: Validity },
}
