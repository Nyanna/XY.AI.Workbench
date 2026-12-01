use arrow::array::FixedSizeListArray;
use arrow::array::Float16Array;

pub(crate) struct VectorColumn<'a> {
    pub(crate) list: &'a FixedSizeListArray,
    pub(crate) values: &'a Float16Array,
    pub(crate) dimension: usize,
}
