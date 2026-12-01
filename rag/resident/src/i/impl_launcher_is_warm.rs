use crate::c::launch_key::LaunchKey;
use crate::h::launcher::Launcher;
use crate::d::phases::Phases;
use crate::a::lock::lock;

impl Launcher {
    pub(crate) fn is_warm(&self, key: &LaunchKey) -> bool {
        lock(&self.seen).warm.contains(key)
    }
}
