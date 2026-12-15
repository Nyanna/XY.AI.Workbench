use crate::a::batch_key::BatchKey;
use std::option::Option;
use std::vec::Vec;

pub(crate) struct TestPayload {
    pub(crate) id: u32,
    pub(crate) key: Option<BatchKey>,
    pub(crate) seqs: Vec<Vec<u32>>,
}
