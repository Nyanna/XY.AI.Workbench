use std::result::Result;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct FixedEmbedding(pub(crate) Vec<Result<u64, String>>, pub(crate) Mutex<usize>);
