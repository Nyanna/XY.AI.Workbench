#[cfg(test)]
use crate::g::materialize::materialize::tests::counting_materialization::CountingMaterialization;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

impl CountingMaterialization {
    pub(crate) fn new(data: Vec<u8>, fail: bool) -> Arc<CountingMaterialization> {
        Arc::new(CountingMaterialization {
            data: Mutex::new(data),
            reads: AtomicUsize::new(0),
            fail,
        })
    }
}
