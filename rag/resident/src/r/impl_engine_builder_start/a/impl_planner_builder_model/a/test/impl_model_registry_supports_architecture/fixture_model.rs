use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::test_dir_model::TestDirModel;

pub(crate) struct FixtureModel {
    pub(crate) _dir: TestDirModel,
    pub(crate) desc: ModelDescriptor,
}
