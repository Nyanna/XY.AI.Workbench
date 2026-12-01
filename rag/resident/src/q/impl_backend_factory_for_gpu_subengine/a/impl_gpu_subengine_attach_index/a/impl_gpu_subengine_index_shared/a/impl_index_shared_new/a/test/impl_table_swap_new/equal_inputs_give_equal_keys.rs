use crate::c::launch_key::LaunchKey;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
use std::collections::HashSet;

#[test]
fn equal_inputs_give_equal_keys() {
    assert_eq!(key_of("score"), key_of("score"));
    let mut set = HashSet::new();
    set.insert(key_of("score"));
    assert!(set.contains(& key_of("score")));
}
