use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::requirements_fn::requirements;

pub(crate) fn metaSubengine(kind: ResourceKind) -> TestMetaSubengine {
    TestMetaSubengine {
        requirementsSubengine: requirements(kind),
        allowed: true,
    }
}
