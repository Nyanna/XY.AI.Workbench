use crate::a::payload_ref::PayloadRef;

pub(crate) fn payload(bytes: &[u8]) -> PayloadRef<'_> {
    PayloadRef { vector: bytes, meta: b"" }
}
