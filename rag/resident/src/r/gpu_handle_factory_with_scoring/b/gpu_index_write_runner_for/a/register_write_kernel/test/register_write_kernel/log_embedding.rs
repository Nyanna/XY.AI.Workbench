use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) type LogEmbedding = Arc<Mutex<Vec<&'static str>>>;
