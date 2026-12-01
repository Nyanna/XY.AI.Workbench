use std::collections::HashMap;
use std::default::Default;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

/// Reference scores per query count, computed once.
#[derive(Default)]
pub(crate) struct ReferenceCache {
    pub(crate) scores: Mutex<HashMap<usize, Arc<Vec<f32>>>>,
}
