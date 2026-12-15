use std::default::Default;
use std::option::Option;
use std::string::String;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

#[derive(Default)]
pub(crate) struct MockLauncherGpuMeasurer {
    pub(crate) launches: AtomicUsize,
    pub(crate) fail: Mutex<Option<String>>,
}
