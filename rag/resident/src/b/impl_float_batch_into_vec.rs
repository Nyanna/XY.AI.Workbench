use crate::a::float_batch::FloatBatch;
use std::vec::Vec;

impl FloatBatch {
    pub(crate) fn into_vec(self) -> Vec<f32> {
        self.data
    }
}
