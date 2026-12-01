use crate::i::lane_state::LaneState;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) type Registry = HashMap<usize, Arc<LaneState>>;
