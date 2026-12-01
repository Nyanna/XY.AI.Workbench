#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::log_engine::LogEngine;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) fn new_logEngine() -> LogEngine {
    Arc::new(Mutex::new(Vec::new()))
}
