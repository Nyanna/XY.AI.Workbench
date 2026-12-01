use crate::k::impl_expansion_control_select::a::candidate_backpressure::CandidateBackpressure;
use crate::a::resource_kind::ResourceKind;
use std::option::Option;

pub(crate) fn candBackpressure(item: u32, first_kind: Option<ResourceKind>) -> CandidateBackpressure<u32> {
    CandidateBackpressure { item, first_kind }
}
