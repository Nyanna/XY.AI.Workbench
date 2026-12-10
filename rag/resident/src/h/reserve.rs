use crate::g::reserved_placement::ReservedPlacement;
use std::boxed::Box;

pub(crate) enum Reserve {
    Present,
    Got(Box<ReservedPlacement>),
    NoRoom,
}
