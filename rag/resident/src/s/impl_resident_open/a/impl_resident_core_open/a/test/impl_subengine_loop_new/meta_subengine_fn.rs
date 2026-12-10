use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::requirements_fn::requirements;

pub(crate) fn metaSubengine(kind: ResourceKind) -> TestMetaSubengine {
    TestMetaSubengine {
        requirementsSubengine: requirements(kind),
        allowed: true,
    }
}
