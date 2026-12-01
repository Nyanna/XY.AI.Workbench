use crate::m::impl_inner_state_place::b::reserved_placement::ReservedPlacement;
use std::boxed::Box;

pub(crate) enum Reserve {
    Present,
    Got(Box<ReservedPlacement>),
    NoRoom,
}
