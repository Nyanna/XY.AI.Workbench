use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::requirements_fn::requirements;

pub(crate) fn metaSubengine(kind: ResourceKind) -> TestMetaSubengine {
    TestMetaSubengine {
        requirementsSubengine: requirements(kind),
        allowed: true,
    }
}
