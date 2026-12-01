use crate::a::extensions::Extensions;
#[cfg(test)]
use crate::i::text_query_fn::a::impl_embedding_task_new::a::impl_extensions_new::tests::not_clone::NotClone;
use std::clone::Clone;

#[test]
fn threads_and_debug() {
    let mut e = Extensions::new();
    e.insert(NotClone(9));
    let c = e.clone();
    let h = std::thread::spawn(move || c.get::<NotClone>().unwrap().0);
    assert_eq!(h.join().unwrap(), 9);
    assert!(format!("{:?}", e) .contains("len"));
}
