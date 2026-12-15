use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::impl_resource_registry_is_loaded::tests::registry_with::registry_with;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::time::Instant;
use std::vec::Vec;
use crate::a::memory_class::MemoryClass::Ram;
use crate::e::init_request::InitRequest::Loading;
use crate::e::init_request::InitRequest::Started;
use std::sync::Barrier;
use std::thread::spawn;

#[test]
fn concurrent_requests_yield_exactly_one_started() {
    let loader = CountingLoader::ok();
    let registry = Arc::new(registry_with("m", Ram, loader.clone()));
    let now = Instant::now();
    let barrier = Arc::new(Barrier::new(8));
    let handles: Vec<_> = (0..8)
        .map(|id| {
            let registry = Arc::clone(&registry);
            let barrier = Arc::clone(&barrier);
            spawn(move || {
                barrier.wait();
                match registry.request_init("m", id, now) {
                    Started(ticket) => {
                        barrier.wait();
                        ticket.run(now).unwrap();
                        1usize
                    }
                    Loading => {
                        barrier.wait();
                        0
                    }
                    _ => panic!("unexpected result"),
                }
            })
        })
        .collect();
    let started: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
    assert_eq!(started, 1);
    assert_eq!(loader.calls(), 1);
    assert!(registry.is_loaded("m"));
}
