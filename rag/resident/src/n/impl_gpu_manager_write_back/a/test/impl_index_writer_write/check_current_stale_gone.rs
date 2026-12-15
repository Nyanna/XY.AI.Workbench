use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::mem_index_consistency::MemIndexConsistency;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::v_::V;
use crate::c::verdict::Verdict;
use crate::e::check::check;
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::ident::ident;
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::pr_consistency::prConsistency;

#[test]
fn check_current_stale_gone() {
    let ix = MemIndexConsistency::new();
    let s = ix.write(EntryId(1), prConsistency(&V, b"")).unwrap();
    let held = EntryIdentity::new(EntryId(1), s);
    assert_eq!(check(& ix, & held), Verdict::Current);
    let s2 = ix.write(EntryId(1), prConsistency(&V, b"x")).unwrap();
    assert_eq!(
        check(& ix, & held), Verdict::Stale { winner : EntryIdentity::new(EntryId(1), s2)
        }
    );
    assert_eq!(check(& ix, & ident(9, 1)), Verdict::Gone);
}
