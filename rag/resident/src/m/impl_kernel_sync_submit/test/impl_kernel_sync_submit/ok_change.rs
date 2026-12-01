use crate::g::change::Change;
use crate::a::change_error::ChangeError;
use crate::f::gap_context::GapContext;
use parking_lot::Mutex;
use std::boxed::Box;
use std::clone::Clone;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn ok_change(log: &Arc<Mutex<Vec<usize>>>, id: usize) -> Change {
    let log = log.clone();
    Box::new(move |_| {
        log.lock().push(id);
        Ok(())
    })
}
