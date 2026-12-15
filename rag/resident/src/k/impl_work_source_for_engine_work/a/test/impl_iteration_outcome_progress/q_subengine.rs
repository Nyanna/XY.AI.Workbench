use crate::d::queue::Queue;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;

pub(crate) type QSubengine = Queue<TestMetaSubengine, u32, (), ()>;
