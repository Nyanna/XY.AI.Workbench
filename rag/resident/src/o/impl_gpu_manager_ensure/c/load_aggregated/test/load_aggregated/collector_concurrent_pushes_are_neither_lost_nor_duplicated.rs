use crate::f::collector_load::CollectorLoad;
use crate::c::entry_set::EntrySet;
use crate::e::load_request::LoadRequest;
use crate::d::scope::Scope;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::request_load::requestLoad;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::set_load::setLoad;
use std::iter::Iterator;
use std::vec::Vec;
use crate::d::scope::Scope::Set;
use std::thread::scope;

#[test]
fn collector_concurrent_pushes_are_neither_lost_nor_duplicated() {
    let c = CollectorLoad::new();
    scope(|s| {
        for t in 0..8u32 {
            let c = &c;
            s.spawn(move || {
                for n in 0..100u64 {
                    c.push(requestLoad(t, setLoad(&[n])));
                }
            });
        }
    });
    assert_eq!(c.len(), 800);
    let drained = c.drain();
    assert_eq!(drained.len(), 800);
    for t in 0..8u32 {
        let seq: Vec<u64> = drained
            .iter()
            .filter(|r| r.index == t)
            .map(|r| match &r.scope {
                Set(s) => s.iter().next().unwrap(),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(seq, (0..100).collect::< Vec < u64 >> ());
    }
}
