#[cfg(test)]
use crate::i::text_query_fn::a::impl_embedding_task_new::a::impl_extensions_new::tests::drop_count::DropCount;
use crate::a::extensions::Extensions;
use std::clone::Clone;
use std::mem::drop;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn dropped_with_last_holder() {
    let n = Arc::new(AtomicUsize::new(0));
    let mut a = Extensions::new();
    a.insert(DropCount(n.clone()));
    let b = a.clone();
    drop(a);
    assert_eq!(n.load(Ordering::SeqCst), 0);
    drop(b);
    assert_eq!(n.load(Ordering::SeqCst), 1);
}
