use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::output_handle::OutputHandle;
use std::fmt;

impl<T> Debug for OutputHandle<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("OutputHandle").field("set", &self.is_set()).finish()
    }
}
