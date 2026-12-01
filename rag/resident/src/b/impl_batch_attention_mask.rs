use crate::a::batch::Batch;

impl Batch {
    pub(crate) fn attention_mask(&self) -> &[u32] {
        &self.attention_mask
    }
}
