use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::a::resource_loader::ResourceLoader;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::g::impl_resource_registry_is_loaded::tests::config_resource::configResource;
use crate::g::impl_resource_registry_is_loaded::tests::load::load;
use parking_lot::Mutex;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::thread;
use std::time::Instant;
use crate::a::memory_class::MemoryClass::Ram;
use crate::a::resource_state::ResourceState::Loading;
use crate::e::init_request::InitRequest::Started;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::channel;
use std::thread::spawn;
use std::thread::yield_now;

#[test]
fn slow_loader_does_not_block_other_resources() {
    struct BlockingLoader(Mutex<Receiver<()>>);
    impl ResourceLoader<u32> for BlockingLoader {
        fn load(&self) -> Result<u32, String> {
            self.0.lock().recv().map_err(|e| e.to_string())?;
            Ok(7)
        }
    }
    let (tx, rx) = channel();
    let registry = Arc::new(ResourceRegistry::new(configResource()));
    registry
        .register(
            "slow".into(),
            Ram,
            Arc::new(BlockingLoader(Mutex::new(rx))),
        )
        .unwrap();
    registry.register("fast".into(), Ram, CountingLoader::ok()).unwrap();
    let now = Instant::now();
    let worker = {
        let registry = Arc::clone(&registry);
        spawn(move || match registry.request_init("slow", 1, now) {
            Started(ticket) => ticket.run(now).unwrap(),
            _ => panic!("expected Started"),
        })
    };
    while registry.state("slow") != Some(Loading) {
        yield_now();
    }
    load(&registry, "fast", now);
    assert!(registry.is_loaded("fast"));
    assert!(matches!(registry.request_init("slow", 2, now), InitRequest::Loading));
    tx.send(()).unwrap();
    worker.join().unwrap();
    assert!(registry.is_loaded("slow"));
}
