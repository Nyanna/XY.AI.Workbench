use crate::a::config_error::ConfigError;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::e::operation_config::OperationConfig;
use crate::h::planned_operation::PlannedOperation;
use crate::a::pooling::Pooling;
use crate::b::scorer_choice::ScorerChoice;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncExpander() {
    fn assert_shareable<T: Send + Sync + 'static>() {}
    assert_shareable::<TaskSpec>();
    assert_shareable::<SimilaritySpec>();
    assert_shareable::<ScorerChoice>();
    assert_shareable::<Pooling>();
    assert_shareable::<ModelDescriptors>();
    assert_shareable::<IdleNotification>();
    assert_shareable::<PlannedOperation>();
    assert_shareable::<OperationConfig>();
    assert_shareable::<ConfigError>();
    assert_shareable::<ExpandErrorExpander>();
}
