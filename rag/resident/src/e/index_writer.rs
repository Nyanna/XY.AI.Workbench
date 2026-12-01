use crate::d::index::Index;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct IndexWriter {
    pub(crate) index: Arc<dyn Index>,
    pub(crate) serial: Mutex<()>,
}
