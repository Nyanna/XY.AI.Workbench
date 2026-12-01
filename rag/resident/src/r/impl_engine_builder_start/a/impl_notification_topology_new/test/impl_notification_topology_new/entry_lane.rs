#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::q_lane::QLane;
use crate::d::queue::Queue;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tk_::Tk;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::entry_with::entry_with;
use std::option::Option;

pub(crate) fn entryLane(queue: &QLane, id: u32, key: Option<&str>, lens: &[usize]) -> Tk {
    entry_with(queue, id, key, lens, true)
}
