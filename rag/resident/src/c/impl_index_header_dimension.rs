use crate::b::index_header::IndexHeader;

impl IndexHeader {
    pub(crate) fn dimension(&self) -> usize {
        self.dimension
    }
}
