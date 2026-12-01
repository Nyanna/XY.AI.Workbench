use crate::c::entry_set::EntrySet;
use crate::b::repr::Repr;

pub(crate) fn is_bitmap(s: &EntrySet) -> bool {
    matches!(s.repr, Repr::Bitmap(_))
}
