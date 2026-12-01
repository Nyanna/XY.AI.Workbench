use crate::b::doorbell::Doorbell;

/// Open gap `(acked, completed]`. Exclusively borrows the `Doorbell`.
#[must_use = "an open gap must be closed"]
pub(crate) struct Gap<'a> {
    pub(crate) doorbell: &'a mut Doorbell,
    pub(crate) first: u64,
    pub(crate) last: u64,
    pub(crate) closed: bool,
}
