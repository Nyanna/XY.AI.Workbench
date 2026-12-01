#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::a::resource_loader::ResourceLoader;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;

impl ResourceLoader<u32> for CountingLoader {
    fn load(&self) -> Result<u32, String> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst) as u32;
        if self.panic {
            panic!("boom");
        }
        match self.fail.lock().clone() {
            Some(message) => Err(message),
            None => Ok(n),
        }
    }
}
