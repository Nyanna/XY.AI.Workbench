use crate::l::communication_slot::CommunicationSlot;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_communication::DirCommunication;
use crate::a::entry_id::EntryId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_communication::EnvCommunication;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::flaky_index::FlakyIndex;
use crate::c::hit_producer::HitProducer;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::log_communication::LogCommunication;
use crate::i::manifest::Manifest;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_mapping::MockMapping;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_readback::MockReadback;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_updates::MockUpdates;
use crate::c::queue_consumer::QueueConsumer;
use crate::d::reference_index::ReferenceIndex;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::segment_spec::SegmentSpec;
use crate::c::write_producer::WriteProducer;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::chain_communication::chainCommunication;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::channel;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::make_specs::make_specs;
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
            inner: ReferenceIndex::new(DTypeD::F32),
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
