use crate::b::weight_info::WeightInfo;
use memmap2::Mmap;
use std::collections::HashMap;
use std::path::PathBuf;
use std::string::String;
use std::vec::Vec;

/// Mapped safetensors file. Immutable after `open`.
#[derive(Debug)]
pub(crate) struct WeightFile {
    pub(crate) mmap: Mmap,
    pub(crate) path: PathBuf,
    pub(crate) data_start: usize,
    pub(crate) infos: Vec<WeightInfo>,
    pub(crate) index: HashMap<String, usize>,
}
