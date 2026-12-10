use crate::a::pull_filter::PullFilter;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
use std::sync::Arc;

pub(crate) fn allow_flag() -> PullFilter<TestMetaSubengine> {
    Arc::new(|m: &TestMetaSubengine| m.allowed)
}
