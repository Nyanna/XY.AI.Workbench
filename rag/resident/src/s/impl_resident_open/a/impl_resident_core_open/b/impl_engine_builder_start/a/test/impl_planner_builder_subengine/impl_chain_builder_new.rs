use crate::b::batch_info::BatchInfo;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::task_spec::TaskSpec;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl ChainBuilder {
    pub(crate) fn new(batch: Option<BatchInfo>) -> Arc<Self> {
        Arc::new(Self {
            batch,
            seen: Mutex::new(Vec::new()),
        })
    }
}
