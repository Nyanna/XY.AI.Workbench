use crate::a::resource_loader::ResourceLoader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_loader::TestLoader;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::AtomicUsize;

impl ResourceLoader<TestHandle> for TestLoader {
    fn load(&self) -> Result<TestHandle, String> {
        if self.fail {
            return Err("load failed".to_string());
        }
        Ok(TestHandle {
            remaining: AtomicUsize::new(self.capacity),
            log: self.log.clone(),
        })
    }
}
