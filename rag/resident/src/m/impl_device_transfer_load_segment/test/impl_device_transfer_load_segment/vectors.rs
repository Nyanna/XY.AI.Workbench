use std::cell::Cell;
use std::collections::HashMap;
use std::vec::Vec;

pub(crate) struct Vectors {
    pub(crate) data: HashMap<u64, Vec<u8>>,
    pub(crate) reads: Cell<usize>,
}
