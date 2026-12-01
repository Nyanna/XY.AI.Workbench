use crate::d::phases::Phases;
use crate::a::reader_id::ReaderId;
use crate::g::table_swap::TableSwap;
use crate::d::warm_up::WarmUp;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

pub(crate) struct Launcher {
    pub(crate) swap: Arc<TableSwap>,
    pub(crate) reader: ReaderId,
    pub(crate) warm: Arc<dyn WarmUp>,
    pub(crate) seen: Mutex<Phases>,
    pub(crate) settled: Condvar,
}

#[cfg(test)]
#[path = "test/launcher.rs"]
mod tests;
