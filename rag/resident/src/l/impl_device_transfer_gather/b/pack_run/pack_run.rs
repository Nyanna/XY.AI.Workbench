use crate::a::entry_id::EntryId;
use crate::l::impl_device_transfer_gather::a::pack_error::PackError;
use crate::l::impl_device_transfer_gather::a::packed_run::PackedRun;
use crate::a::shared_bytes::SharedBytes;
use crate::d::staging_error::StagingError;
use crate::a::stamp::Stamp;
use crate::l::impl_device_transfer_gather::b::pack_run::a::place::place;
use crate::l::impl_device_transfer_gather::a::pack_error::PackError::Exhausted;
use crate::l::impl_device_transfer_gather::a::pack_error::PackError::Staging;
use std::default::Default;
use std::ops::Deref;
use std::ops::FnMut;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// Packs the leading entries of `items` into one slot of `slot_size` bytes. Entries without a
/// stamp are removed and take no space. An entry that does not fit ends the run and stays in
/// `pending` with its payload; if it is the first present entry, the run fails as exhausted.
/// `write(from, to, bytes)` zero-fills `[from, to)` and then stores `bytes` at `to`.
pub(crate) fn pack_run(
    items: &[(EntryId, Option<Stamp>)],
    pending: &mut Option<SharedBytes>,
    slot_size: u64,
    align: u64,
    mut read: impl FnMut(EntryId) -> SharedBytes,
    mut write: impl FnMut(u64, u64, &[u8]) -> Result<(), StagingError>,
) -> Result<PackedRun, PackError> {
    let mut run = PackedRun::default();
    let mut cur = 0u64;
    for &(entry, stamp) in items {
        if stamp.is_none() {
            run.removed += 1;
            continue;
        }
        let data = pending.take().unwrap_or_else(|| read(entry));
        let len = data.len() as u64;
        let Some(off) = place(cur, len, align, slot_size) else {
            if run.entries.is_empty() {
                return Err(Exhausted);
            }
            *pending = Some(data);
            break;
        };
        write(cur, off, &*data).map_err(Staging)?;
        run.entries.push(entry);
        run.stamps.push(stamp);
        run.offsets.push(off);
        cur = off + len;
    }
    run.end = cur;
    Ok(run)
}
