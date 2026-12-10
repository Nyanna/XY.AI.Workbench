#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::task_spec::TaskSpec;

impl ChainBuilder {
    pub(crate) fn built(&self) -> usize {
        self.seen.lock().unwrap().len()
    }
}
