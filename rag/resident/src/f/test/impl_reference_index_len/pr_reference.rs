use crate::a::payload_ref::PayloadRef;

pub(crate) fn prReference<'a>(v: &'a [u8], m: &'a [u8]) -> PayloadRef<'a> {
    PayloadRef { vector: v, meta: m }
}
