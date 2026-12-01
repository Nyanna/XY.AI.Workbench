use crate::b::index_error::IndexError;
use std::option::Option;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct FakeSelector {
    pub(crate) cells: Vec<u64>,
    pub(crate) error: Option<IndexError>,
    pub(crate) calls: Mutex<Vec<(u32, Option<f32>)>>,
}
