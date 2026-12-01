use std::vec::Vec;

pub(crate) struct Flaky {
    pub(crate) data: Vec<u8>,
    pub(crate) pos: usize,
    pub(crate) interrupt_next: bool,
}
