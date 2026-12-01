use crate::a::owned_payload::OwnedPayload;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
use std::convert::From;

impl From<PayloadIndex> for OwnedPayload {
    fn from(payload: PayloadIndex) -> Self {
        OwnedPayload {
            vector: payload.vector.to_vec(),
            meta: payload.meta.to_vec(),
        }
    }
}
