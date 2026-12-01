use crate::k::impl_expansion_control_select::a::candidate_backpressure::CandidateBackpressure;
use crate::h::expansion_control::ExpansionControl;
use crate::a::resource_kind::ResourceKind;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl ExpansionControl {
    /// Index of the first candidate whose first kind is underserved, else `0`.
    /// `None` only for empty `candidates`.
    pub(crate) fn select<T>(&self, candidates: &[CandidateBackpressure<T>]) -> Option<usize> {
        if candidates.is_empty() {
            return None;
        }
        let underserved = self.underserved_unsorted();
        let preferred = candidates
            .iter()
            .position(|candidate| {
                candidate.first_kind.is_some_and(|kind| underserved.contains(&kind))
            });
        Some(preferred.unwrap_or(0))
    }
}
