#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::chunk_struct::Chunk;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::meta::Meta;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::no_planner::NoPlanner;
use crate::b::planned_op::PlannedOp;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use std::convert::Infallible;
use std::result::Result;
use std::vec::Vec;

impl TaskPlanner<(), (), (), Meta, Chunk> for NoPlanner {
    type Error = Infallible;

    fn expand(&self, _: &Task<(), (), ()>) -> Result<Vec<PlannedOp<Meta, Chunk>>, Self::Error> {
        unreachable!()
    }
}
