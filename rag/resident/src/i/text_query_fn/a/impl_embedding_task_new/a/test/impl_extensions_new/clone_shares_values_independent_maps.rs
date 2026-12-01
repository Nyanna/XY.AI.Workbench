use crate::a::extensions::Extensions;
#[cfg(test)]
use crate::i::text_query_fn::a::impl_embedding_task_new::a::impl_extensions_new::tests::not_clone::NotClone;
use std::clone::Clone;

#[test]
fn clone_shares_values_independent_maps() {
    let mut a = Extensions::new();
    a.insert(NotClone(3));
    let mut b = a.clone();
    let pa = a.get::<NotClone>().unwrap() as *const NotClone;
    let pb = b.get::<NotClone>().unwrap() as *const NotClone;
    assert_eq!(pa, pb);
    b.insert(1u8);
    assert!(a.get::< u8 > ().is_none());
    assert!(b.remove::< NotClone > ());
    assert_eq!(a.get::< NotClone > ().unwrap().0, 3);
}
