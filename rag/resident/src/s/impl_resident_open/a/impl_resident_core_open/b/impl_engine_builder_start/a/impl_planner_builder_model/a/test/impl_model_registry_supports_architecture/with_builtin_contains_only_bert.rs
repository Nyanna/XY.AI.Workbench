use crate::e::model_registry::ModelRegistry;
use std::string::ToString;

#[test]
fn with_builtin_contains_only_bert() {
    let registry = ModelRegistry::with_builtin();
    assert_eq!(registry.architectures(), vec!["bert".to_string()]);
    assert!(registry.supports_architecture("bert"));
}
