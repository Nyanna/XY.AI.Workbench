use crate::a::advice_advice::AdviceAdvice;
use crate::b::byte_range::ByteRange;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;

impl IndexResidency {
    /// Hints `WillNeed` for `range` and tracks it as used now.
    pub(crate) fn secure_residency(&self, range: ByteRange) {
        self.inner.hint(range.offset, range.len, AdviceAdvice::WillNeed);
    }
}
