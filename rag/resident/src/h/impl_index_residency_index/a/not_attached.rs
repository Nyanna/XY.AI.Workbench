use crate::a::residency_error_index::ResidencyErrorIndex;
use crate::a::residency_error_index::ResidencyErrorIndex::NotAttached;

pub(crate) fn not_attached() -> ResidencyErrorIndex {
    NotAttached
}
