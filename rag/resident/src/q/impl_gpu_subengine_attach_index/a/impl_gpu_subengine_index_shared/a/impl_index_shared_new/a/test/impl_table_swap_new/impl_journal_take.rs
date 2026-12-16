use std::mem::take as mem_take;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::string::String;
use std::vec::Vec;

impl Journal {
    pub(crate) fn take(&self) -> Vec<String> {
        mem_take(&mut *lock(&self.0))
    }
}
