use crate::i::text_query_fn::a::impl_embedding_task_new::a::impl_extensions_new::tests::drop_count::DropCount;
use std::ops::Drop;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl Drop for DropCount {
    fn drop(&mut self) {
        self.0.fetch_add(1, SeqCst);
    }
}
