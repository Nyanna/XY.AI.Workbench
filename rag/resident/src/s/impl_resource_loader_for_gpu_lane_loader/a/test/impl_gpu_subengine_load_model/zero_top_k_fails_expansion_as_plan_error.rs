use crate::c::capability_set::CapabilitySet;
use crate::a::config_error::ConfigError;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_plan_error::resident_plan_error;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use std::clone::Clone;
use std::ops::Fn;
use std::option::Option::None;
use std::string::ToString;
use crate::c::plan_error::PlanError::Expand;
use crate::g::task_spec::TaskSpec::Similarity;

#[test]
fn zero_top_k_fails_expansion_as_plan_error() {
    let spec = search_task(0).spec();
    let Similarity(similarity) = &spec else {
        panic!("search must resolve to a similarity spec");
    };
    assert_eq!(similarity.params.top_k, 0);
    let descriptor = e5_descriptor();
    let mut models = ModelDescriptors::new();
    models.insert(descriptor.model_id.clone(), descriptor);
    let error = expand(&spec, &models, &CapabilitySet::new(), None).unwrap_err();
    assert_eq!(error, ExpandErrorExpander::Config(ConfigError::ZeroTopK));
    let plan_error = Expand(error);
    let mapped = resident_plan_error()(&plan_error);
    assert_eq!(mapped, ResidentTaskError::Plan(plan_error.to_string()));
}
