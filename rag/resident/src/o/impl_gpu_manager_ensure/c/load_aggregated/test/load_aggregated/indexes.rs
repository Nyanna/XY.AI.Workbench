#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use std::collections::HashMap;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn indexes(list: Vec<(u32, FakeIndexLoad)>) -> HashMap<u32, Arc<FakeIndexLoad>> {
    list.into_iter().map(|(k, i)| (k, Arc::new(i))).collect()
}
