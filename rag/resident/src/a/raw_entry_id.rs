/// Raw entry identifier used in entry sets and load plans.
///
/// A plain `u64` alias: ranges, `len() -> u128` and `u64::MAX` need integer arithmetic. The typed
/// identifier is `EntryId`; the two convert with `From` and `EntrySet::{from_entry_ids, entry_ids}`.
pub(crate) type RawEntryId = u64;

#[cfg(test)]
#[path = "test/raw_entry_id.rs"]
mod tests;
