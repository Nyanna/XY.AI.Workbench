use crate::b::transformer_model::TransformerModel;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn model_is_send_sync_static() {
    fn assert_traits<T: Send + Sync + 'static>() {}
    assert_traits::<TransformerModel>();
}
