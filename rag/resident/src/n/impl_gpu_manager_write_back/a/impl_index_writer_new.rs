use crate::d::index::Index;
use crate::e::index_writer::IndexWriter;
use std::sync::Arc;
use std::sync::Mutex;

impl IndexWriter {
    pub(crate) fn new(index: Arc<dyn Index>) -> IndexWriter {
        IndexWriter {
            index,
            serial: Mutex::new(()),
        }
    }
}
