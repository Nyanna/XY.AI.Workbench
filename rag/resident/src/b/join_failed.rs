use crate::a::residency_error_index::ResidencyErrorIndex;
use crate::a::residency_error_index::ResidencyErrorIndex::TaskAborted;

pub(crate) fn join_failed<E>(_: E) -> ResidencyErrorIndex {
    TaskAborted
}
