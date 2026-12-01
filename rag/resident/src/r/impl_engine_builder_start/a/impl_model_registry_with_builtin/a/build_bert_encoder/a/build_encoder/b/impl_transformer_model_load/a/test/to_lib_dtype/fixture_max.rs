use crate::a::lib_tensor::LibTensor;
use crate::b::ram_source::RamSource;
use std::vec::Vec;

pub(crate) struct FixtureMax {
    pub(crate) src: RamSource,
    pub(crate) slots: Vec<Vec<f32>>,
    pub(crate) offsets: Vec<u64>,
    pub(crate) tensor: LibTensor,
}
