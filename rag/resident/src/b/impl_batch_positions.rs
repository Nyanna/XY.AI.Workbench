use crate::a::batch::Batch;

impl Batch {
    pub(crate) fn positions(&self) -> &[u32] {
        &self.positions
    }
}
