use serde::Deserialize;
use std::string::String;
use std::vec::Vec;

#[derive(Deserialize)]
pub(crate) struct RawEntry {
    pub(crate) dtype: String,
    pub(crate) shape: Vec<usize>,
    pub(crate) data_offsets: [u64; 2],
}
