use crate::e::cell_selector::CellSelector;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::f::resolve_context::ResolveContext;
use std::option::Option::Some;
use std::option::Option;

pub(crate) fn ctx<'a>(
    index: &'a FakeIndexScope,
    selector: Option<&'a FakeSelector>,
) -> ResolveContext<'a> {
    ResolveContext {
        index: Some(index),
        cell_selector: selector.map(|s| s as &dyn CellSelector),
    }
}
