use crate::c::affinity::Affinity;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn requirement_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<ResourceRequirements>();
    check::<ResourceKind>();
    check::<ExecutionEnvironment>();
    check::<ModelId>();
    check::<IndexId>();
    check::<Affinity>();
}
