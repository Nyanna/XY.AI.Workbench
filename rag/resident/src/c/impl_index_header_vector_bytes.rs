use crate::b::index_header::IndexHeader;

impl IndexHeader {
    pub(crate) fn vector_bytes(&self) -> usize {
        self.dimension.saturating_mul(2)
    }
}
