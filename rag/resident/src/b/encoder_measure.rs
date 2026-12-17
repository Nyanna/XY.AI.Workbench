use crate::a::batch::Batch;
use std::vec::Vec;

pub(crate) struct EncoderMeasure<F> {
    pub(crate) execute: F,
    pub(crate) fixtures: Vec<Batch>,
    pub(crate) reference: Vec<Vec<Vec<f32>>>,
    pub(crate) dimension: usize,
}
