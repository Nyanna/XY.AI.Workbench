use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::m::impl_inner_state_place::a::target_placement::TargetPlacement;
use std::sync::Arc;

pub(crate) struct ReservedPlacement {
    pub(crate) target: TargetPlacement,
    pub(crate) writer: Arc<SegmentWriter>,
    pub(crate) view: SegmentView,
    pub(crate) reservation: Reservation,
    pub(crate) in_flight: bool,
}
