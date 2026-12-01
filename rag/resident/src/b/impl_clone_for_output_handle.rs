use crate::a::output_handle::OutputHandle;
use std::clone::Clone;
use std::sync::Arc;

impl<T> Clone for OutputHandle<T> {
    fn clone(&self) -> Self {
        Self {
            cell: Arc::clone(&self.cell),
        }
    }
}
