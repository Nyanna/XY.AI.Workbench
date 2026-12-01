use crate::d::queue::Queue;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;

pub(crate) type QSubengine = Queue<TestMetaSubengine, u32, (), ()>;
