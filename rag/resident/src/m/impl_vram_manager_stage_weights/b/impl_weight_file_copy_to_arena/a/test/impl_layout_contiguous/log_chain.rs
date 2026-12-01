use crate::g::chain_input::ChainInput;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) type LogChain = Arc<Mutex<Vec<(usize, ChainInput)>>>;
