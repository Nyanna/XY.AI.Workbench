use crate::a::pull_filter::PullFilter;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
use std::sync::Arc;

pub(crate) fn allow_flag() -> PullFilter<TestMetaSubengine> {
    Arc::new(|m: &TestMetaSubengine| m.allowed)
}
