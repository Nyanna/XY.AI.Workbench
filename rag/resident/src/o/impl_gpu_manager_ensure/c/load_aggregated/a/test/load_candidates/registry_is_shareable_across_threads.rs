use crate::c::entry_set::EntrySet;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::tree_index::tree_index;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;
use crate::d::scope::Scope::Range;
use std::thread::spawn;

#[test]
fn registry_is_shareable_across_threads() {
    let registry = Arc::new(ScopeResolverRegistry::default());
    let index = Arc::new(tree_index());
    let handles: Vec<_> = (0..4u64)
        .map(|t| {
            let (registry, index) = (registry.clone(), index.clone());
            spawn(move || {
                let c = ResolveContext {
                    index: Some(&*index),
                    cell_selector: None,
                };
                let out = registry
                    .resolve(
                        &Range {
                            start: t,
                            end: t + 3,
                        },
                        &c,
                    )
                    .unwrap();
                out.len()
            })
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().unwrap(), 3);
    }
}
