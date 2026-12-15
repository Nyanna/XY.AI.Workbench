use crate::a::owned_payload::OwnedPayload;

pub(crate) fn ownedOwned(i: u64) -> OwnedPayload {
    OwnedPayload {
        vector: vec![i as u8; 4],
        meta: vec![i as u8 + 100],
    }
}
