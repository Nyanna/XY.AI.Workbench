use crate::a::float_batch::FloatBatch;

impl FloatBatch {
    pub(crate) fn rows(&self) -> usize {
        self.rows
    }
}
