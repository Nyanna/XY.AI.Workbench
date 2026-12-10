#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::all_methods::ALL_METHODS;
use crate::a::access_method::AccessMethod;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;

pub(crate) fn tree_index() -> FakeIndexScope {
    let mut index = FakeIndexScope::new(&ALL_METHODS).with_entries(&[1, 2, 3]);
    index.tree.insert(10, vec![3, 5, 9]);
    index.tree.insert(11, vec![]);
    index.cells.insert(1, vec![1, 2]);
    index.cells.insert(2, vec![2, 3]);
    index.cells.insert(3, vec![40, 41]);
    index.cells.insert(4, vec![50]);
    index
}
