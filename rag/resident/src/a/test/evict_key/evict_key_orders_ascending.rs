use crate::a::evict_key::EvictKey;

#[test]
fn evict_key_orders_ascending() {
    let mut keys = vec![EvictKey(9), EvictKey(2), EvictKey(5)];
    keys.sort();
    assert_eq!(keys, vec![EvictKey(2), EvictKey(5), EvictKey(9)]);
}
