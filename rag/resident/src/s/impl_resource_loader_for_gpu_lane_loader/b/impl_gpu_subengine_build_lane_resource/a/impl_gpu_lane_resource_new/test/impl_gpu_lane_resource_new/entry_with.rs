use crate::a::batch_key::BatchKey;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::q_lane::QLane;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::c::ticket::Ticket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::tk_::Tk;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option;
use std::string::ToString;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Encoder;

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
            Encoder,
            Any,
        ),
    };
    let seqs = lens.iter().map(|&l| vec![7u32; l]).collect();
    queue.push(meta, TestPayload { id, key, seqs })
}
