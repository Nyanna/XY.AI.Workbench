#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::log_engine::LogEngine;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) fn new_logEngine() -> LogEngine {
    Arc::new(Mutex::new(Vec::new()))
}
