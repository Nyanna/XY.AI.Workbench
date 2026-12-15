use crate::a::advice::AdviceAdvice;
use crate::b::byte_range::ByteRange;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;
use crate::a::advice::AdviceAdvice::WillNeed;

impl IndexResidency {
    /// Hints `WillNeed` for `range` and tracks it as used now.
    pub(crate) fn secure_residency(&self, range: ByteRange) {
        self.inner.hint(range.offset, range.len, WillNeed);
    }
}
