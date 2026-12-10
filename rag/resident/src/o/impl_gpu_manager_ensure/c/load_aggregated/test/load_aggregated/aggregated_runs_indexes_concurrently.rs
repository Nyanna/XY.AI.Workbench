#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::o::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::e::load_request::LoadRequest;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::indexes::indexes;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::request_load::requestLoad;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::run_load::runLoad;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::set_load::setLoad;
use std::clone::Clone;
use std::ops::Index;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

#[test]
fn aggregated_runs_indexes_concurrently() {
    let counter = Arc::new(AtomicUsize::new(0));
    let idx = indexes(
        vec![
            (1, FakeIndexLoad::new(& [1]).with_rendezvous(Arc::clone(& counter))), (2,
                                                                                    FakeIndexLoad::new(& [1]).with_rendezvous(Arc::clone(& counter))),
        ],
    );
    let out = runLoad(vec![requestLoad(1, setLoad(& [1])), requestLoad(2, setLoad(& [1]))], &idx);
    assert_eq!(out.len(), 2);
    assert!(idx[& 1].rendezvous_met());
    assert!(idx[& 2].rendezvous_met());
}
