use crate::h::launcher::Launcher;
use crate::a::reader_id::ReaderId;
use crate::g::table_swap::TableSwap;
use std::sync::Arc;

pub(crate) struct Setup {
    pub(crate) swap: Arc<TableSwap>,
    pub(crate) reader: ReaderId,
    pub(crate) launcher: Launcher,
}
