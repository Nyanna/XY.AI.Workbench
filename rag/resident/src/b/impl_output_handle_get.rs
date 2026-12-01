use crate::a::output_handle::OutputHandle;
use std::option::Option;

impl<T> OutputHandle<T> {
    pub(crate) fn get(&self) -> Option<&T> {
        self.cell.get()
    }
}
