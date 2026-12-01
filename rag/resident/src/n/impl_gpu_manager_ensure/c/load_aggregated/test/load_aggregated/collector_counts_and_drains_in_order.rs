use crate::f::collector_load::CollectorLoad;
use crate::e::load_request::LoadRequest;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::request_load::requestLoad;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::set_load::setLoad;

#[test]
fn collector_counts_and_drains_in_order() {
    let c = CollectorLoad::new();
    assert!(c.is_empty());
    assert_eq!(c.len(), 0);
    c.push(requestLoad(2, setLoad(&[1])));
    c.push(requestLoad(1, setLoad(&[2])));
    c.push(requestLoad(2, setLoad(&[1])));
    assert_eq!(c.len(), 3);
    assert!(! c.is_empty());
    let drained = c.drain();
    assert_eq!(
        drained, vec![requestLoad(2, setLoad(& [1])), requestLoad(1, setLoad(& [2])), requestLoad(2, setLoad(&
        [1]))]
    );
    assert!(c.is_empty());
    assert!(c.drain().is_empty());
}
