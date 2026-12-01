use crate::i::processor::Processor;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_processor_new::tests::test_planner_processor::TestPlannerProcessor;

pub(crate) type P = Processor<u32, u32, (), u32, u32, (), (), TestPlannerProcessor>;
