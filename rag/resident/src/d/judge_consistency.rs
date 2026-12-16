use crate::c::verdict::Verdict::Current;
use crate::c::verdict::Verdict::Gone;
use crate::c::verdict::Verdict::Stale;
use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::a::stamp::Stamp;
use crate::c::verdict::Verdict;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

pub(crate) fn judgeConsistency(held: &EntryIdentity, current: Option<Stamp>) -> Verdict {
    match current {
        None => Gone,
        Some(s) => {
            let winner = EntryIdentity::new(held.id, s);
            if winner.stamp == held.stamp {
                Current
            } else {
                Stale { winner }
            }
        }
    }
}
