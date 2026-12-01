use crate::a::write_span::WriteSpan;

impl WriteSpan {
    /// `offset + len`; overflow-free because it was checked at grant time.
    pub(crate) fn end(&self) -> u64 {
        self.offset.saturating_add(self.len)
    }
}
