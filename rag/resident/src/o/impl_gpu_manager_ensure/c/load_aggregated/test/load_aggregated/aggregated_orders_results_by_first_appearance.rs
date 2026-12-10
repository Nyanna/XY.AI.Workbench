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
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn aggregated_orders_results_by_first_appearance() {
    let idx = indexes(
        vec![
            (1, FakeIndexLoad::new(& [1])), (2, FakeIndexLoad::new(& [2])), (3, FakeIndexLoad::new(&
            [3])),
        ],
    );
    let out = runLoad(
        vec![
            requestLoad(3, setLoad(& [3])), requestLoad(1, setLoad(& [1])), requestLoad(3, setLoad(& [3])),
            requestLoad(2, setLoad(& [2])),
        ],
        &idx,
    );
    let keys: Vec<u32> = out.iter().map(|l| l.index).collect();
    assert_eq!(keys, vec![3, 1, 2]);
}
