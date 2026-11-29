use super::super::super::_4::_3::_2::_1::layout::{DType, Layout};
use super::*;
fn assert_thread_safe<T: Send + Sync + 'static>() {}
#[test]
fn types_are_send_sync_staticGpu() {
    assert_thread_safe::<GpuBackendGpu>();
    assert_thread_safe::<PinnedBuffer>();
    assert_thread_safe::<BackendErrorMemory>();
}
const TEST_MIBGpu: u64 = 1024 * 1024;
fn capsGpu() -> ArenaCapacities {
    let mut caps = ArenaCapacities::default();
    caps.set(ArenaKind::Weights, 8 * TEST_MIBGpu);
    caps.set(ArenaKind::IndexSegments, 8 * TEST_MIBGpu);
    caps.set(ArenaKind::Workspace, 8 * TEST_MIBGpu);
    caps.set(ArenaKind::Staging, 4 * TEST_MIBGpu);
    caps.set(ArenaKind::ParameterBlock, TEST_MIBGpu);
    caps.set(ArenaKind::MappedHost, 2 * TEST_MIBGpu);
    caps
}
/// `None` when no usable Nvidia device is present.
fn backendGpu() -> Option<GpuBackendGpu> {
    match GpuBackendGpu::new(DeviceHandle::Gpu(0), capsGpu(), TEST_MIBGpu) {
        Ok(b) => Some(b),
        Err(BackendErrorMemory::DeviceMemoryUnavailable(reason)) => {
            eprintln!("skipped, no device: {reason}");
            None
        }
        Err(e) => panic!("unexpected error: {e}"),
    }
}
fn pinned(b: &GpuBackendGpu, data: &[u8]) -> PinnedBuffer {
    let mut buf = b.allocate_pinned(data.len()).unwrap();
    buf.as_mut_slice().copy_from_slice(data);
    buf
}
#[test]
fn cpu_device_is_unavailable() {
    let err = GpuBackendGpu::new(DeviceHandle::Cpu, capsGpu(), 0).unwrap_err();
    assert!(matches!(err, BackendErrorMemory::DeviceMemoryUnavailable(_)));
}
#[test]
fn error_display_textsGpu() {
    let e = BackendErrorMemory::Transfer {
        direction: TransferDirection::D2D,
        reason: "same arena".to_string(),
    };
    assert_eq!(e.to_string(), "transfer D2D failed: same arena");
    assert_eq!(BackendErrorMemory::StaleRegion.to_string(), "stale Region");
    assert_eq!(
        BackendErrorMemory::DeviceMemoryUnavailable("x".into()).to_string(),
        "Device-Speicher nicht verfügbar: x"
    );
}
#[test]
fn creation_reports_layout_and_zeroed_state() {
    let Some(b) = backendGpu() else { return };
    let c = b.capacities();
    assert_eq!(c.get(ArenaKind::Staging), 0);
    assert_eq!(c.get(ArenaKind::Weights), 8 * TEST_MIBGpu);
    assert!(b.mapped_device_addr().is_some());
    assert_eq!(b.device(), DeviceHandle::Gpu(0));
    assert_eq!(b.available(ArenaKind::Staging), Ok(0));
    assert_eq!(b.available(ArenaKind::Weights), Ok(8 * TEST_MIBGpu));
    let budget = b.budget().unwrap();
    assert!(budget.total >= budget.free && budget.total > 0);
    assert_eq!(budget.generation_reserve, 0);
}
#[test]
fn oversized_request_does_not_fit() {
    let mut caps = ArenaCapacities::default();
    caps.set(ArenaKind::Weights, u64::MAX / 2);
    match GpuBackendGpu::new(DeviceHandle::Gpu(0), caps, 0) {
        Err(BackendErrorMemory::Budget(_)) | Err(BackendErrorMemory::DeviceMemoryUnavailable(_)) => {}
        other => panic!("unexpected: {other:?}"),
    }
}
#[test]
fn allocation_rounds_and_validates() {
    let Some(b) = backendGpu() else { return };
    let r = b.allocate(ArenaKind::Weights, 100, 16).unwrap();
    assert_eq!(r.len(), 256);
    assert_eq!(r.offset() % 256, 0);
    for (size, align) in [(0, 1), (8, 0), (8, 3), (8, 512), (u64::MAX, 1)] {
        assert_eq!(
            b.allocate(ArenaKind::Weights, size, align),
            Err(BackendErrorMemory::AllocationFailed)
        );
    }
    assert!(
        matches!(b.allocate(ArenaKind::Weights, 16 * TEST_MIBGpu, 1),
        Err(BackendErrorMemory::OutOfMemory { .. }))
    );
    assert!(
        matches!(b.allocate(ArenaKind::Staging, 256, 1), Err(BackendErrorMemory::OutOfMemory {
        .. }))
    );
    b.free(&r).unwrap();
    assert_eq!(b.free(& r), Err(BackendErrorMemory::StaleRegion));
}
#[test]
fn upload_download_roundtrip_pinned_and_pageable() {
    let Some(b) = backendGpu() else { return };
    let region = b.allocate(ArenaKind::Weights, 1024, 1).unwrap();
    let data: Vec<u8> = (0..1024u32).map(|i| (i % 251) as u8).collect();
    b.upload(&region, HostSource::Pageable(&data)).unwrap().wait().unwrap();
    let out = pinned(&b, &vec![0xAA; 1024]);
    b.download(&region, &out).unwrap().wait().unwrap();
    assert_eq!(out.as_slice(), & data[..]);
    let src = pinned(&b, &vec![0x5C; 512]);
    b.upload(&region, HostSource::Pinned(&src)).unwrap().wait().unwrap();
    let out = pinned(&b, &vec![0; 1024]);
    b.download(&region, &out).unwrap().wait().unwrap();
    assert!(out.as_slice() [..512].iter().all(|& v | v == 0x5C));
    assert_eq!(& out.as_slice() [512..], & data[512..]);
}
#[test]
fn fresh_blocks_are_zeroed() {
    let Some(b) = backendGpu() else { return };
    let region = b.allocate(ArenaKind::Workspace, 512, 1).unwrap();
    let out = pinned(&b, &vec![0xFF; 512]);
    b.download(&region, &out).unwrap().wait().unwrap();
    assert!(out.as_slice().iter().all(|& v | v == 0));
}
#[test]
fn transfer_error_ordering() {
    let Some(b) = backendGpu() else { return };
    let a = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    let a2 = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    let w = b.allocate(ArenaKind::Workspace, 256, 1).unwrap();
    let same = b.copy_d2d(&a, &a2, 16).unwrap_err();
    assert_eq!(
        same, BackendErrorMemory::Transfer { direction : TransferDirection::D2D, reason :
        "same arena".to_string() }
    );
    assert!(
        matches!(b.copy_d2d(& a, & w, 257), Err(BackendErrorMemory::Transfer { direction :
        TransferDirection::D2D, .. }))
    );
    assert!(
        matches!(b.upload(& a, HostSource::Pageable(& [0u8; 300])),
        Err(BackendErrorMemory::Transfer { direction : TransferDirection::H2D, .. }))
    );
    let big = pinned(&b, &vec![0; 300]);
    assert!(
        matches!(b.download(& a, & big), Err(BackendErrorMemory::Transfer { direction :
        TransferDirection::D2H, .. }))
    );
    b.free(&w).unwrap();
    assert_eq!(b.copy_d2d(& a, & w, 16).unwrap_err(), BackendErrorMemory::StaleRegion);
    assert_eq!(
        b.upload(& w, HostSource::Pageable(& [0u8; 4])).unwrap_err(),
        BackendErrorMemory::StaleRegion
    );
}
#[test]
fn d2d_copies_and_zero_length_returns_event() {
    let Some(b) = backendGpu() else { return };
    let src = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    let dst = b.allocate(ArenaKind::IndexSegments, 256, 1).unwrap();
    let data: Vec<u8> = (0..256u32).map(|i| i as u8).collect();
    b.upload(&src, HostSource::Pageable(&data)).unwrap();
    b.copy_d2d(&src, &dst, 256).unwrap().wait().unwrap();
    let out = pinned(&b, &vec![0; 256]);
    b.download(&dst, &out).unwrap().wait().unwrap();
    assert_eq!(out.as_slice(), & data[..]);
    assert!(b.copy_d2d(& src, & dst, 0).unwrap().wait().is_ok());
}
#[test]
fn mapped_access_checks_in_order() {
    let Some(b) = backendGpu() else { return };
    let m = b.allocate(ArenaKind::MappedHost, 512, 1).unwrap();
    b.mapped_write(&m, 10, &[1, 2, 3]).unwrap();
    let mut got = [0u8; 3];
    b.mapped_read(&m, 10, &mut got).unwrap();
    assert_eq!(got, [1, 2, 3]);
    b.mapped_write(&m, 0, &[]).unwrap();
    let w = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    assert_eq!(
        b.mapped_read(& w, 0, & mut got), Err(BackendErrorMemory::ArenaMismatch { expected :
        ArenaKind::MappedHost, found : ArenaKind::Weights })
    );
    assert_eq!(
        b.mapped_write(& m, 510, & [0; 4]),
        Err(BackendErrorMemory::Access(AccessError::OutOfBounds { offset : 510, len : 4,
        region_len : 512 }))
    );
    assert!(
        matches!(b.mapped_write(& m, usize::MAX, & [0; 4]),
        Err(BackendErrorMemory::Access(AccessError::OutOfBounds { .. })))
    );
    b.free(&m).unwrap();
    assert_eq!(b.mapped_read(& m, 0, & mut got), Err(BackendErrorMemory::StaleRegion));
}
#[test]
fn deferred_free_keeps_region_live_until_event_completes() {
    let Some(b) = backendGpu() else { return };
    let r = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    let (event, control) = Event::mock();
    let before = b.available(ArenaKind::Weights).unwrap();
    b.free_deferred(&r, event).unwrap();
    assert_eq!(b.available(ArenaKind::Weights).unwrap(), before);
    control.complete();
    let again = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    assert_eq!(again.offset(), r.offset());
}
#[test]
fn pinned_buffers_are_zeroed_and_sized() {
    let Some(b) = backendGpu() else { return };
    let buf = b.allocate_pinned(4096).unwrap();
    assert_eq!(buf.len(), 4096);
    assert!(buf.as_slice().iter().all(|& v | v == 0));
    assert!(b.allocate_pinned(0).unwrap().is_empty());
    assert!(
        matches!(b.allocate_pinned(usize::MAX),
        Err(BackendErrorMemory::DeviceMemoryUnavailable(_)))
    );
}
#[test]
fn wrap_tensor_views_device_memory() {
    let Some(b) = backendGpu() else { return };
    let region = b.allocate(ArenaKind::Weights, 16, 4).unwrap();
    let values = [1.0f32, 2.0, 3.0, 4.0];
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    b.upload(&region, HostSource::Pageable(&bytes)).unwrap().wait().unwrap();
    let layout = Layout::contiguous(&[4], DType::F32);
    let tensor = unsafe { b.wrap_tensor(&region, &layout) }.unwrap();
    assert_eq!(tensor.dims(), & [4]);
    assert_eq!(tensor.to_host_bytes().unwrap(), bytes);
    drop(tensor);
    b.free(&region).unwrap();
    assert!(
        matches!(unsafe { b.wrap_tensor(& region, & layout) },
        Err(BackendErrorMemory::StaleRegion))
    );
}
#[test]
fn shutdown_invalidates_everything_and_is_idempotent() {
    let Some(b) = backendGpu() else { return };
    let r = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    let m = b.allocate(ArenaKind::MappedHost, 256, 1).unwrap();
    b.shutdown();
    b.shutdown();
    assert_eq!(b.mapped_device_addr(), None);
    assert_eq!(
        b.upload(& r, HostSource::Pageable(& [1])).unwrap_err(),
        BackendErrorMemory::StaleRegion
    );
    assert_eq!(b.mapped_write(& m, 0, & [1]), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.available(ArenaKind::Weights), Ok(0));
}
#[test]
fn concurrent_transfers_are_covered_by_their_events() {
    let Some(b) = backendGpu() else { return };
    let b = Arc::new(b);
    let handles: Vec<_> = (0..4u8)
        .map(|i| {
            let b = Arc::clone(&b);
            std::thread::spawn(move || {
                let r = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
                let data = vec![i + 1; 256];
                b.upload(&r, HostSource::Pageable(&data)).unwrap();
                let out = pinned(&b, &vec![0; 256]);
                b.download(&r, &out).unwrap().wait().unwrap();
                assert!(out.as_slice().iter().all(|& v | v == i + 1));
                b.free(&r).unwrap();
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}
