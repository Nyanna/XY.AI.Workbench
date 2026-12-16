use crate::a::output_handle::OutputHandle;

impl<T> OutputHandle<T> {
    pub(crate) fn is_set(&self) -> bool {
        self.cell.get().is_some()
    }
}
