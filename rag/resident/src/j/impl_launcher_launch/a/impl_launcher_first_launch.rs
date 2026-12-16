use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::h::launcher::Launcher;
use crate::d::phases::Phases;
use crate::d::warm_up::WarmUp;
use crate::i::warming_ticket::WarmingTicket;
use crate::a::lock::lock;
use crate::d::launch_error::LaunchError::WarmUp as LaunchErrorWarmUp;
use std::clone::Clone;
use std::mem::drop;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::PoisonError;

impl Launcher {
    /// `true` if this call ran the warm-up hook for a new key. Callers with the same key
    /// wait while the hook runs; if it fails, one of them runs the hook next.
    pub(crate) fn first_launch(&self, key: &LaunchKey) -> Result<bool, LaunchError> {
        let mut phases = lock(&self.seen);
        loop {
            if phases.warm.contains(key) {
                return Ok(false);
            }
            if !phases.warming.contains(key) {
                break;
            }
            phases = self.settled.wait(phases).unwrap_or_else(PoisonError::into_inner);
        }
        phases.warming.insert(key.clone());
        drop(phases);
        let mut ticket = WarmingTicket {
            launcher: self,
            key,
            success: false,
        };
        match self.warm.warm_up(key) {
            Ok(()) => {
                ticket.success = true;
                Ok(true)
            }
            Err(text) => Err(LaunchErrorWarmUp(text)),
        }
    }
}
