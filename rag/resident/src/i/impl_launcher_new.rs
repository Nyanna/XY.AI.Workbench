use crate::h::launcher::Launcher;
use crate::d::phases::Phases;
use crate::a::reader_id::ReaderId;
use crate::g::table_swap::TableSwap;
use crate::d::warm_up::WarmUp;
use std::default::Default;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

impl Launcher {
    pub(crate) fn new(
        swap: Arc<TableSwap>,
        reader: ReaderId,
        warm_up: Arc<dyn WarmUp>,
    ) -> Launcher {
        Launcher {
            swap,
            reader,
            warm: warm_up,
            seen: Mutex::new(Phases::default()),
            settled: Condvar::new(),
        }
    }
}
