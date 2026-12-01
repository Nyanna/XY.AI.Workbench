use crate::h::entry_kernel::EntryKernel;
use std::sync::Arc;

pub(crate) struct ChangeHandle {
    pub(crate) entry: Arc<EntryKernel>,
}
