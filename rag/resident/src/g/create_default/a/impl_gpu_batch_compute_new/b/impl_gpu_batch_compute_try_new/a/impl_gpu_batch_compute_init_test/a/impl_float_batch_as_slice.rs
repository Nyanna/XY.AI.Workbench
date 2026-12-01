use crate::a::float_batch::FloatBatch;

impl FloatBatch {
    pub(crate) fn as_slice(&self) -> &[f32] {
        &self.data
    }
}
