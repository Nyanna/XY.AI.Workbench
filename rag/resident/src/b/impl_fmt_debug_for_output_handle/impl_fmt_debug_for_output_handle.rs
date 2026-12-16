use crate::a::output_handle::OutputHandle;
use std::fmt;

impl<T> fmt::Debug for OutputHandle<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutputHandle").field("set", &self.is_set()).finish()
    }
}
