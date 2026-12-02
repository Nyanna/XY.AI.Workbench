use crate::a::config_error::ConfigError;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::c::capability_set::CapabilitySet;
use crate::c::plan_error::PlanError;
use crate::d::model_descriptors::ModelDescriptors;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::search_task::search_task;
use crate::t::resident_plan_error::resident_plan_error;
use crate::t::resident_task_error::ResidentTaskError;

#[test]
fn zero_top_k_fails_expansion_as_plan_error() {
    let spec = search_task(0).spec();
    let TaskSpec::Similarity(similarity) = &spec else {
        panic!("search must resolve to a similarity spec");
    };
    assert_eq!(similarity.params.top_k, 0);
    let descriptor = e5_descriptor();
    let mut models = ModelDescriptors::new();
    models.insert(descriptor.model_id.clone(), descriptor);
    let error = expand(&spec, &models, &CapabilitySet::new(), None).unwrap_err();
    assert_eq!(error, ExpandErrorExpander::Config(ConfigError::ZeroTopK));
    let plan_error = PlanError::Expand(error);
    let mapped = resident_plan_error()(&plan_error);
    assert_eq!(mapped, ResidentTaskError::Plan(plan_error.to_string()));
}
