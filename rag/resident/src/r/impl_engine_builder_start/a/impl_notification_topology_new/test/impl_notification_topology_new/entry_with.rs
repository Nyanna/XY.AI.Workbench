use crate::a::batch_key::BatchKey;
use crate::a::execution_environment::ExecutionEnvironment;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::q_lane::QLane;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tk_::Tk;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option;
use std::string::ToString;

pub(crate) fn entry_with(
    queue: &QLane,
    id: u32,
    key: Option<&str>,
    lens: &[usize],
    allowed: bool,
) -> Tk {
    let key = key.map(|k| BatchKey(k.to_string()));
    let meta = TestMetaLane {
        key: key.clone(),
        lens: lens.to_vec(),
        allowed,
        requirements: ResourceRequirements::new(
            ResourceKind::Encoder,
            ExecutionEnvironment::Any,
        ),
    };
    let seqs = lens.iter().map(|&l| vec![7u32; l]).collect();
    queue.push(meta, TestPayload { id, key, seqs })
}
