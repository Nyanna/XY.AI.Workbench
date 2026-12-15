use crate::a::pull_filter::PullFilter;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
use std::sync::Arc;

pub(crate) fn allow_flag() -> PullFilter<TestMetaSubengine> {
    Arc::new(|m: &TestMetaSubengine| m.allowed)
}
