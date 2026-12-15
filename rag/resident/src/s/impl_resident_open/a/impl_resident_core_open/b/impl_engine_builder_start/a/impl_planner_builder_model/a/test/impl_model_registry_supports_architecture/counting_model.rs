use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::counting_factory::CountingFactory;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::c::model_descriptor::ModelDescriptor;
use std::clone::Clone;
use std::option::Option;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) fn countingModel(
    fx: &FixtureModel,
    fail: Option<&str>,
) -> (Arc<CountingFactory>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let factory = Arc::new(CountingFactory {
        calls: Arc::clone(&calls),
        source: fx.desc.clone(),
        fail: fail.map(str::to_string),
    });
    (factory, calls)
}
