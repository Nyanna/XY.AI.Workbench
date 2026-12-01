use crate::e::memory_backend::MemoryBackend;
use std::option::Option::None;
use std::option::Option;

#[test]
fn memory_backend_is_object_safe() {
    fn check(_: Option<&dyn MemoryBackend>) {}
    check(None);
}
