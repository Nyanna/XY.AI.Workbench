#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::log_engine::LogEngine;
use crate::a::lock::lock;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

pub(crate) fn entriesEngine(log: &LogEngine) -> Vec<String> {
    lock(log).clone()
}
