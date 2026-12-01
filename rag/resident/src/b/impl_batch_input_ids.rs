use crate::a::batch::Batch;

impl Batch {
    pub(crate) fn input_ids(&self) -> &[u32] {
        &self.input_ids
    }
}
