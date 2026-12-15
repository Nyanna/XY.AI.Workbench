use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_resource_key::cpu_resource_key;
use std::convert::Into;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::execution_environment::ExecutionEnvironment::Any;

#[test]
fn keys_follow_the_resource_kind() {
    let full = |kind| {
        ResourceRequirements::new(kind, Any)
            .with_model(ModelId("e5".into()))
            .with_index(IndexId("docs".into()))
    };
    let key = |kind| cpu_resource_key(&full(kind));
    assert_eq!(key(ResourceKind::Tokenizer).as_deref(), Some("tok:e5"));
    assert_eq!(key(ResourceKind::Normalizer).as_deref(), Some("tok:e5"));
    assert_eq!(key(ResourceKind::Encoder).as_deref(), Some("enc:e5"));
    assert_eq!(key(ResourceKind::Index).as_deref(), Some("index:docs"));
    assert_eq!(key(ResourceKind::Scorer).as_deref(), Some("scorer:docs"));
    assert_eq!(key(ResourceKind::CrossEncoder), None);
    let bare = |kind| cpu_resource_key(&ResourceRequirements::new(kind, Any));
    assert_eq!(bare(ResourceKind::Encoder), None);
    assert_eq!(bare(ResourceKind::Scorer), None);
}
