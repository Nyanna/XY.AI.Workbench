use crate::l::communication_slot::CommunicationSlot;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::dir_communication::DirCommunication;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::flaky_index::FlakyIndex;
use crate::c::hit_producer::HitProducer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::log_communication::LogCommunication;
use crate::i::manifest::Manifest;
use crate::j::mapping_snapshot::MappingSnapshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_mapping::MockMapping;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_readback::MockReadback;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_updates::MockUpdates;
use crate::c::queue_consumer::QueueConsumer;
use crate::d::reference_index::ReferenceIndex;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::segment_spec::SegmentSpec;
use crate::c::write_producer::WriteProducer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::chain_communication::chainCommunication;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::channel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::make_specs::make_specs;
use std::clone::Clone;
use std::collections::BTreeSet;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl EnvCommunication {
    pub(crate) fn new(generations: usize) -> EnvCommunication {
        let log = LogCommunication::default();
        let mut dir = DirCommunication::default();
        let specs: Vec<Vec<SegmentSpec>> = (0..generations)
            .map(|_| make_specs(&mut dir))
            .collect();
        let manifests: Vec<Arc<Manifest>> = chainCommunication(specs)
            .into_iter()
            .map(Arc::new)
            .collect();
        let last = manifests.len() - 1;
        let snap = MappingSnapshot {
            current: Arc::clone(&manifests[last]),
            previous: last.checked_sub(1).map(|i| Arc::clone(&manifests[i])),
        };
        let (writes, hits, consumer) = channel(16, 16);
        let readback = Arc::new(MockReadback {
            log: Arc::clone(&log),
            failing: Mutex::new(BTreeSet::new()),
        });
        let dir = Arc::new(dir);
        let mapping = Arc::new(MockMapping {
            snap: Mutex::new(snap),
            log: Arc::clone(&log),
        });
        let updates = Arc::new(
            Mutex::new(MockUpdates {
                pending: BTreeSet::new(),
                log: Arc::clone(&log),
            }),
        );
        let residency = Arc::new(Mutex::new(ResidencyDirectory::new()));
        let index = Arc::new(FlakyIndex {
            inner: ReferenceIndex::new(DType::F32),
            failing: Mutex::new(BTreeSet::new()),
        });
        let slot = CommunicationSlot::new(
            consumer,
            readback.clone(),
            dir.clone(),
            mapping.clone(),
            updates.clone(),
            residency.clone(),
        );
        EnvCommunication {
            slot,
            writes,
            hits,
            dir,
            updates,
            residency,
            readback,
            index,
            manifests,
            log,
        }
    }
}
