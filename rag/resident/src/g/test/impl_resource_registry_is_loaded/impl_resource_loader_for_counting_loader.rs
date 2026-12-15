use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::a::resource_loader::ResourceLoader;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl ResourceLoader<u32> for CountingLoader {
    fn load(&self) -> Result<u32, String> {
        let n = self.calls.fetch_add(1, SeqCst) as u32;
        if self.panic {
            panic!("boom");
        }
        match self.fail.lock().clone() {
            Some(message) => Err(message),
            None => Ok(n),
        }
    }
}
