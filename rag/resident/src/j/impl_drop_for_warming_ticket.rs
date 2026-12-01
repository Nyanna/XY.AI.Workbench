use crate::c::launch_key::LaunchKey;
use crate::h::launcher::Launcher;
use crate::d::phases::Phases;
use crate::i::warming_ticket::WarmingTicket;
use crate::a::lock::lock;
use std::clone::Clone;
use std::mem::drop;
use std::ops::Drop;

impl Drop for WarmingTicket<'_> {
    fn drop(&mut self) {
        let mut phases = lock(&self.launcher.seen);
        phases.warming.remove(self.key);
        if self.success {
            phases.warm.insert(self.key.clone());
        }
        drop(phases);
        self.launcher.settled.notify_all();
    }
}
