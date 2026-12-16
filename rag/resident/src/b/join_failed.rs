use crate::a::residency_error_index::ResidencyErrorIndex::TaskAborted;
use crate::a::residency_error_index::ResidencyErrorIndex;

pub(crate) fn join_failed<E>(_: E) -> ResidencyErrorIndex {
    TaskAborted
}
