use std::option::Option;
use std::vec::Vec;

pub(crate) struct Seg {
        pub(crate) first: u32,
        pub(crate) count: u32,
        pub(crate) pad_len: u32,
        pub(crate) lens: Option<Vec<u32>>,
    }
