use crate::e::model_registry::ModelRegistry;
use std::default::Default;

#[test]
fn new_registry_is_empty_and_default_matches() {
    for registry in [ModelRegistry::new(), ModelRegistry::default()] {
        assert!(registry.architectures().is_empty());
        assert!(! registry.supports_architecture("bert"));
    }
}
