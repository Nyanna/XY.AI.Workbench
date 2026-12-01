#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::log_engine::LogEngine;
use crate::a::lock::lock;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

pub(crate) fn entriesEngine(log: &LogEngine) -> Vec<String> {
    lock(log).clone()
}
