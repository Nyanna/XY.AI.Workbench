use crate::d::index::Index;
use std::sync::Arc;

pub(crate) struct FixedIndex(pub(crate) Arc<dyn Index>);
